use super::jwt::JWTService;
use super::tg_bot::TelegramOTPService;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
use argon2::PasswordHash as ArgonPasswordHash;
use argon2::{password_hash::PasswordVerifier, Argon2};
use chrono::{DateTime, Duration, TimeDelta, Utc};
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::identifiers::UserID;
use domain::entities::password_hash::PasswordHash;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::{User, UserRole};
use domain::errors::{ApiError, ErrorHandlingUtils};
use infrastructure::logging::mock_logger::MockLogger;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
struct PasswordLoginBanTimeout(TimeDelta);

impl Default for PasswordLoginBanTimeout {
    fn default() -> Self {
        Self(TimeDelta::minutes(5))
    }
}

#[derive(Clone)]
struct TriesLeft(u8);

impl Default for TriesLeft {
    fn default() -> Self {
        Self(3)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RequestOTP {
    pub username: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyOTPRequest {
    pub username: String,
    pub otp_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerifyPasswordRequest {
    pub user_id: i32,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AuthResponse {
    pub user_id: i32,
    pub authentication_complete: bool,
    pub password_required: bool,
    pub password_outdated: bool,
    pub token: Option<String>,
    pub message: String,
}

#[derive(Clone)]
struct InternalUser {
    pub id: UserID<i32>,
    pub role: UserRole,
    pub password_hash: Option<PasswordHash>,
    pub password_created: Option<DateTime<Utc>>,
    pub tries_left: TriesLeft,
    pub password_login_ban_start_time: Option<DateTime<Utc>>,
}

impl InternalUser {
    fn new_from_domain_user(user: &User<i32>) -> Self {
        let (password_hash, password_created) = match user.get_password_hash() {
            Some(hash) => (
                Some(hash.clone()),
                Some(
                    user.get_password_created()
                        .expect("password_created should be set"),
                ),
            ),
            None => (None, None),
        };

        Self {
            id: user.get_id().clone(),
            role: user.get_role(),
            password_hash,
            password_created,
            tries_left: Default::default(),
            password_login_ban_start_time: Default::default(),
        }
    }
}

#[derive(Clone)]
pub struct AuthService {
    jwt_service: Arc<JWTService>,
    telegram_service: Arc<TelegramOTPService>,
    users: Arc<RwLock<HashMap<i32, InternalUser>>>,
    password_login_ban_timeout: PasswordLoginBanTimeout,
}

impl Debug for AuthService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthService").finish()
    }
}

impl AuthService {
    pub fn new(jwt_service: JWTService, telegram_service: TelegramOTPService) -> Self {
        let users = HashMap::new();
        Self {
            jwt_service: Arc::new(jwt_service),
            telegram_service: Arc::new(telegram_service),
            users: Arc::new(RwLock::new(users)),
            password_login_ban_timeout: Default::default(),
        }
    }

    pub async fn request_otp(
        &self,
        tg_account_raw: &str,
        user_repo: Arc<
            RwLock<
                infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
            >,
        >,
        request_id: Uuid,
        otp_request_id: Option<String>,
    ) -> Result<AuthResponse, ApiError> {
        let user = self
            .find_or_create_user(tg_account_raw, user_repo, request_id)
            .await?;
        self.update_internal_user(&user).await;
        self.send_otp_to_user(tg_account_raw, &user, otp_request_id)
            .await
    }

    pub async fn generate_jwt(
        &self,
        user_id: UserID<i32>,
        user_role: UserRole,
        password_created: Option<DateTime<Utc>>,
    ) -> Result<AuthResponse, ApiError> {
        let password_outdated = self.is_password_outdated(password_created);

        self.jwt_service
            .generate_token(user_id.clone(), user_role)
            .map(|token| AuthResponse {
                user_id: *user_id.inner(),
                authentication_complete: true,
                password_outdated,
                token: Some(token),
                ..Default::default()
            })
            .map_err(|_| ErrorHandlingUtils::application_error("JWT generation error", None))
    }

    pub async fn verify_otp(
        &self,
        raw_username: &str,
        otp_code: &str,
        otp_request_id: Option<String>,
    ) -> Result<AuthResponse, ApiError> {
        let tg_account = self.parse_tg_account(raw_username)?;
        let (user_id, user_role) = self
            .verify_otp_code(&tg_account, otp_code, otp_request_id)
            .await?;

        self.handle_verified_otp_user(user_id, user_role).await
    }

    pub async fn verify_password(
        &self,
        user_id: i32,
        password: &str,
    ) -> Result<AuthResponse, ApiError> {
        let mut users = self.users.write().await;
        let user = users
            .get_mut(&user_id)
            .ok_or_else(|| ErrorHandlingUtils::forbidden_error("user not found"))?;

        self.validate_user_can_attempt_password_login(user).await?;
        self.attempt_password_verification(user, password).await
    }

    pub fn verify_token(&self, token: &str) -> Result<(UserID<i32>, UserRole), ApiError> {
        self.jwt_service.extract_user_info_from_token(token)
    }

    pub fn set_password_login_ban_timeout(&mut self, timeout: TimeDelta) {
        self.password_login_ban_timeout = PasswordLoginBanTimeout(timeout);
    }

    async fn find_or_create_user(
        &self,
        tg_account_raw: &str,
        user_repo: Arc<
            RwLock<
                infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
            >,
        >,
        request_id: Uuid,
    ) -> Result<User<i32>, ApiError> {
        let repo = &*user_repo.write().await;
        let tg_account = self.parse_tg_account_raw(tg_account_raw)?;

        let user = self
            .find_user_by_tg_account(repo, request_id, &tg_account)
            .await?;

        match user {
            Some(user) => Ok(user),
            None => self.create_new_user(repo, request_id, tg_account).await,
        }
    }

    fn parse_tg_account_raw(&self, tg_account_raw: &str) -> Result<TgAccount, ApiError> {
        TgAccount::new(tg_account_raw).map_err(|e| {
            ErrorHandlingUtils::invalid_request_data_format(
                "invalid tg account format",
                Some(Box::new(e)),
            )
        })
    }

    async fn find_user_by_tg_account(
        &self,
        repo: &infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
        request_id: Uuid,
        tg_account: &TgAccount,
    ) -> Result<Option<User<i32>>, ApiError> {
        let use_case = FindUserByTgAccountUseCase::new(repo, &MockLogger);
        use_case.execute(request_id, tg_account.clone()).await
    }

    async fn create_new_user(
        &self,
        repo: &infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
        request_id: Uuid,
        tg_account: TgAccount,
    ) -> Result<User<i32>, ApiError> {
        let creation_use_case = CreateUserUseCase::new(repo, &MockLogger);
        let user_creation_request =
            UserCreationRequest::new(None, None, None, None, tg_account.0.to_owned(), None);

        creation_use_case
            .execute(request_id, user_creation_request)
            .await?;

        let find_use_case = FindUserByTgAccountUseCase::new(repo, &MockLogger);
        find_use_case
            .execute(request_id, tg_account)
            .await?
            .ok_or_else(|| ErrorHandlingUtils::application_error("search event error", None))
    }

    async fn update_internal_user(&self, user: &User<i32>) {
        let mut users = self.users.write().await;

        let internal_user = users
            .entry(*user.get_id().inner())
            .or_insert(InternalUser::new_from_domain_user(user));
        // internal_user.id = user.get_id().to_owned();
        internal_user.role = user.get_role();
        internal_user.password_hash = user.get_password_hash();
        internal_user.password_created = user.get_password_created();
    }

    async fn send_otp_to_user(
        &self,
        tg_account_raw: &str,
        user: &User<i32>,
        otp_request_id: Option<String>,
    ) -> Result<AuthResponse, ApiError> {
        let users = self.users.read().await;
        let internal_user = users
            .get(user.get_id().inner())
            .expect("User should exist after update_internal_user");

        let tg_account = TgAccount::new(tg_account_raw).expect("Valid tg_account already verified");

        match self
            .telegram_service
            .send_otp(
                tg_account,
                internal_user.id.clone(),
                internal_user.role,
                otp_request_id,
            )
            .await
        {
            Ok(_) => Ok(AuthResponse {
                user_id: *internal_user.id.inner(),
                password_required: user.is_password_set(),
                message: format!("OTP sent to {}", tg_account_raw),
                ..Default::default()
            }),
            Err(e) => Ok(AuthResponse {
                user_id: *internal_user.id.inner(),
                password_required: user.is_password_set(),
                message: format!("Failed to send OTP: {}", e),
                ..Default::default()
            }),
        }
    }

    fn is_password_outdated(&self, password_created: Option<DateTime<Utc>>) -> bool {
        password_created
            .map(|created| Utc::now() - created >= Duration::days(365))
            .unwrap_or(false)
    }

    fn parse_tg_account(&self, raw_username: &str) -> Result<TgAccount, ApiError> {
        TgAccount::new(format!("@{}", raw_username).as_str()).map_err(|e| {
            ErrorHandlingUtils::application_error(format!("{}", e).as_str(), Some(Box::new(e)))
        })
    }

    async fn verify_otp_code(
        &self,
        tg_account: &TgAccount,
        otp_code: &str,
        otp_request_id: Option<String>,
    ) -> Result<(UserID<i32>, UserRole), ApiError> {
        self.telegram_service
            .verify_otp(tg_account, otp_code, otp_request_id)
            .await
    }

    async fn handle_verified_otp_user(
        &self,
        user_id: UserID<i32>,
        user_role: UserRole,
    ) -> Result<AuthResponse, ApiError> {
        let users = self.users.read().await;
        let user = users
            .get(user_id.inner())
            .ok_or_else(|| ErrorHandlingUtils::forbidden_error("user not found"))?;

        if user.password_hash.is_some() {
            return Ok(AuthResponse {
                user_id: *user.id.inner(),
                password_required: true,
                ..Default::default()
            });
        }

        self.generate_jwt(user_id, user_role, None).await
    }

    async fn validate_user_can_attempt_password_login(
        &self,
        user: &mut InternalUser,
    ) -> Result<(), ApiError> {
        if let Some(password_login_ban_start_time) = user.password_login_ban_start_time.as_ref() {
            if Utc::now() - password_login_ban_start_time < self.password_login_ban_timeout.0 {
                return Err(ErrorHandlingUtils::too_many_requests(
                    "maximum tries exceeded",
                ));
            } else {
                user.password_login_ban_start_time = None;
                user.tries_left = TriesLeft::default();
            }
        }

        if user.tries_left.0 == 0 {
            return Err(ErrorHandlingUtils::too_many_requests(
                "maximum tries exceeded",
            ));
        }

        Ok(())
    }

    async fn attempt_password_verification(
        &self,
        user: &mut InternalUser,
        password: &str,
    ) -> Result<AuthResponse, ApiError> {
        let hash = user
            .password_hash
            .as_ref()
            .ok_or_else(|| ErrorHandlingUtils::client_error("user has no password", None))?;

        let password_created = user
            .password_created
            .expect("password_created should be set for users with password");

        match self.check_password_match(password, hash) {
            Ok(true) => {
                self.generate_jwt(user.id.clone(), user.role, Some(password_created))
                    .await
            }
            Ok(false) => {
                user.tries_left.0 -= 1;
                if user.tries_left.0 == 0 {
                    user.password_login_ban_start_time = Some(Utc::now());
                }
                Err(ErrorHandlingUtils::forbidden_error("password mismatch"))
            }
            Err(e) => Err(e),
        }
    }

    fn check_password_match(&self, password: &str, hash: &PasswordHash) -> Result<bool, ApiError> {
        let parsed_hash = ArgonPasswordHash::new(hash.0.as_str())
            .map_err(|_| ErrorHandlingUtils::application_error("password verifying error", None))?;

        let result = Argon2::default().verify_password(password.as_bytes(), &parsed_hash);
        Ok(result.is_ok())
    }
}
