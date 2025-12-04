use super::jwt::JWTService;
use super::tg_bot::TelegramOTPService;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
use argon2::PasswordHash as ArgonPasswordHash;
use chrono::{DateTime, Duration, TimeDelta, Utc};
// use chrono::{DateTime, Utc};
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::identifiers::UserID;
use domain::entities::password_hash::PasswordHash;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::UserRole;
use domain::errors::{ApiError, ErrorHandlingUtils};
use infrastructure::logging::mock_logger::MockLogger;
// use log::error;
use argon2::{password_hash::PasswordVerifier, Argon2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Debug;
// use std::error::Error;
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
struct User {
    pub id: UserID<i32>,
    pub role: UserRole,
    pub password_hash: Option<PasswordHash>,
    pub password_created: Option<DateTime<Utc>>,
    pub tries_left: TriesLeft,
    pub password_login_ban_start_time: Option<DateTime<Utc>>,
}

// #[derive(Clone)]
// pub enum AuthState {
//     Initiated {
//         user: User,
//         otp_code: String,
//         created_at: DateTime<Utc>,
//     },
//     TelegramComplete {
//         user: User,
//         requires_password: bool,
//         created_at: DateTime<Utc>,
//     },
//     Completed {
//         user: User,
//         access_token: String,
//         created_at: DateTime<Utc>,
//     },
// }

#[derive(Clone)]
pub struct AuthService {
    jwt_service: Arc<JWTService>,
    telegram_service: Arc<TelegramOTPService>,
    // auths_in_process: HashMap<Uuid, AuthState>,
    users: Arc<RwLock<HashMap<i32, User>>>,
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
            // auths_in_process: Default::default(),
            users: Arc::new(RwLock::new(users)),
            password_login_ban_timeout: Default::default(),
        }
    }

    pub async fn request_otp(
        &self,
        tg_account_raw: &str,
        user_repo: std::sync::Arc<
            tokio::sync::RwLock<
                infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
            >,
        >,
        request_id: Uuid,
        otp_request_id: Option<String>,
    ) -> Result<AuthResponse, ApiError> {
        let repo = &*user_repo.write().await;
        let use_case = FindUserByTgAccountUseCase::new(repo, &MockLogger);
        let tg_account = match TgAccount::new(tg_account_raw) {
            Ok(tg_account) => tg_account,
            Err(e) => {
                let err = ErrorHandlingUtils::invalid_request_data_format(
                    "invalid tg account format",
                    Some(Box::new(e)),
                );
                return Err(err);
            }
        };
        let res = use_case.execute(request_id, tg_account.clone()).await;
        let user = match res {
            Ok(user_option) => match user_option {
                Some(user) => user,
                None => {
                    let creation_use_case = CreateUserUseCase::new(repo, &MockLogger);
                    let user_creation_request = UserCreationRequest::new(
                        None,
                        None,
                        None,
                        None,
                        tg_account.0.to_owned(),
                        None,
                    );
                    let creation_result = creation_use_case
                        .execute(request_id, user_creation_request)
                        .await;
                    let _new_id = match creation_result {
                        Ok(new_id) => new_id,
                        Err(e) => return Err(e),
                    };
                    if let Ok(Some(created_user)) =
                        use_case.execute(request_id, tg_account.clone()).await
                    {
                        created_user
                    } else {
                        let e = ErrorHandlingUtils::application_error("search event error", None);
                        return Err(e);
                    }
                }
            },
            Err(e) => return Err(e),
        };
        let password_required = user.is_password_set();
        let mut users = self.users.write().await;
        let (password_hash, password_created) = match user.get_password_hash() {
            Some(hash) => (
                Some(hash),
                Some(
                    user.get_password_created()
                        .expect("password_created should be set"),
                ),
            ),
            None => (None, None),
        };
        let internal_user = users.entry(*user.get_id().inner()).or_insert(User {
            id: user.get_id().clone(),
            role: user.get_role(),
            password_hash: password_hash.clone(),
            password_created: password_created.clone(),
            tries_left: Default::default(),
            password_login_ban_start_time: Default::default(),
        });
        internal_user.id = user.get_id().to_owned();
        internal_user.role = user.get_role();
        internal_user.password_hash = password_hash;
        internal_user.password_created = password_created;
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
            Ok(_) => {
                // let new_auth_process = AuthState::Initiated {
                //     user: user.clone(),
                //     otp_code,
                //     created_at: Utc::now(),
                // };
                // self.auths_in_process.insert(request_id, new_auth_process);
                // self.auths_in_process.get(&request_id).;
                Ok(AuthResponse {
                    user_id: *internal_user.id.inner(),
                    password_required,
                    message: format!("OTP sent to {}", tg_account_raw),
                    ..Default::default()
                })
            }
            Err(e) => Ok(AuthResponse {
                user_id: *internal_user.id.inner(),
                password_required,
                message: format!("Failed to send OTP: {}", e),
                ..Default::default()
            }),
        }
    }

    pub async fn generate_jwt(
        &self,
        user_id: UserID<i32>,
        user_role: UserRole,
        password_created: Option<DateTime<Utc>>,
    ) -> Result<AuthResponse, ApiError> {
        let password_outdated = if let Some(password_created) = password_created {
            Utc::now() - password_created >= Duration::days(365)
        } else {
            false
        };
        match self.jwt_service.generate_token(user_id.clone(), user_role) {
            Ok(token) => Ok(AuthResponse {
                user_id: *user_id.inner(),
                authentication_complete: true,
                password_outdated,
                token: Some(token),
                ..Default::default()
            }),
            Err(_) => {
                let err = ErrorHandlingUtils::application_error("JWT generation error", None);
                return Err(err);
            }
        }
    }

    pub async fn verify_otp(
        &self,
        raw_username: &str,
        otp_code: &str,
        otp_request_id: Option<String>,
    ) -> Result<AuthResponse, ApiError> {
        let tg_account = TgAccount::new(format!("@{}", raw_username).as_str()).map_err(|e| {
            ErrorHandlingUtils::application_error(format!("{}", e).as_str(), Some(Box::new(e)))
        })?;

        match self
            .telegram_service
            .verify_otp(&tg_account, otp_code, otp_request_id)
            .await
        {
            Ok((user_id, user_role)) => {
                let users = self.users.read().await;
                match users.get(user_id.inner()) {
                    Some(user) => {
                        if user.password_hash.is_some() {
                            return Ok(AuthResponse {
                                user_id: *user.id.inner(),
                                password_required: true,
                                ..Default::default()
                            });
                        }
                        self.generate_jwt(user_id, user_role, None).await
                    }
                    None => {
                        let err = ErrorHandlingUtils::forbidden_error("user not found");
                        return Err(err);
                    }
                }
            }
            Err(e) => Err(e),
        }
    }

    fn check_password_match(password: &str, hash: &PasswordHash) -> Result<bool, ApiError> {
        let parsed_hash = match ArgonPasswordHash::new(hash.0.as_str()) {
            Ok(hash) => hash,
            Err(_) => {
                let err = ErrorHandlingUtils::application_error("password verifying error", None);
                return Err(err);
            }
        };
        let result = Argon2::default().verify_password(password.as_bytes(), &parsed_hash);
        Ok(result.is_ok())
    }

    pub async fn verify_password(
        &self,
        user_id: i32,
        password: &str,
    ) -> Result<AuthResponse, ApiError> {
        let mut users = self.users.write().await;
        let (hash, id, role, password_created, user) = match users.get_mut(&user_id) {
            Some(user) => match user.password_hash.clone() {
                Some(hash) => (
                    hash,
                    user.id.clone(),
                    user.role,
                    Some(
                        user.password_created
                            .expect("user.password_created should be set"),
                    ),
                    user,
                ),
                None => {
                    let err = ErrorHandlingUtils::client_error("user has no password", None);
                    return Err(err);
                }
            },
            None => {
                let err = ErrorHandlingUtils::forbidden_error("user not found");
                return Err(err);
            }
        };

        if let Some(password_login_ban_start_time) = user.password_login_ban_start_time.as_ref() {
            if Utc::now() - password_login_ban_start_time < self.password_login_ban_timeout.0 {
                let err = ErrorHandlingUtils::too_many_requests("maximum tries exceeded");
                return Err(err);
            }
            user.password_login_ban_start_time = None;
            user.tries_left = TriesLeft::default();
        }

        if user.tries_left.0 == 0 {
            user.password_login_ban_start_time = Some(Utc::now());
            let err = ErrorHandlingUtils::too_many_requests("maximum tries exceeded");
            return Err(err);
        }
        match Self::check_password_match(password, &hash) {
            Ok(false) => {
                user.tries_left.0 -= 1;
                let err = ErrorHandlingUtils::forbidden_error("password mismatch");
                return Err(err);
            }
            Ok(true) => self.generate_jwt(id, role, password_created).await,
            Err(_) => {
                let err = ErrorHandlingUtils::application_error("Can't compare passwords", None);
                return Err(err);
            }
        }
    }

    pub fn verify_token(&self, token: &str) -> Result<(UserID<i32>, UserRole), ApiError> {
        self.jwt_service.extract_user_info_from_token(token)
    }

    pub fn set_password_login_ban_timeout(&mut self, timeout: TimeDelta) {
        self.password_login_ban_timeout = PasswordLoginBanTimeout(timeout);
    }
}
