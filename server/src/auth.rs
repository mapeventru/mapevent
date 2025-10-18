use crate::jwt::JWTService;
use crate::tg_bot::TelegramOTPService;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::identifiers::UserID;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::UserRole;
use domain::errors::{ApiError, ErrorHandlingUtils};
use infrastructure::logging::mock_logger::MockLogger;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::debug;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub otp_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OTPRequest {
    pub username: String,
    // pub user_id: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OTPResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Clone)]
pub struct AuthService {
    jwt_service: Arc<JWTService>,
    telegram_service: Arc<TelegramOTPService>,
    users: Arc<RwLock<HashMap<i32, User>>>,
}

#[derive(Clone)]
struct User {
    pub id: UserID<i32>,
    pub role: UserRole,
    pub _tg_account: TgAccount,
}

impl AuthService {
    pub fn new(jwt_service: JWTService, telegram_service: TelegramOTPService) -> Self {
        let users = HashMap::new();
        Self {
            jwt_service: Arc::new(jwt_service),
            telegram_service: Arc::new(telegram_service),
            users: Arc::new(RwLock::new(users)),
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
    ) -> Result<OTPResponse, Box<dyn std::error::Error>> {
        let repo = &*user_repo.write().await;
        let use_case = FindUserByTgAccountUseCase::new(repo, &MockLogger);
        debug!("tg_account_raw: {}", tg_account_raw);
        let tg_account = TgAccount::new(tg_account_raw)?;
        let res = use_case.execute(request_id, tg_account.clone()).await;
        let user = match res {
            Ok(user_option) => match user_option {
                Some(user) => user,
                None => {
                    let creation_use_case = CreateUserUseCase::new(repo, &MockLogger);
                    let user_creation_request =
                        UserCreationRequest::new(None, None, None, None, tg_account.0.to_owned());
                    let creation_result = creation_use_case
                        .execute(request_id, user_creation_request)
                        .await;
                    let _new_id = match creation_result {
                        Ok(new_id) => new_id,
                        Err(e) => return Err(Box::new(e)),
                    };
                    if let Ok(Some(created_user)) =
                        use_case.execute(request_id, tg_account.clone()).await
                    {
                        created_user
                    } else {
                        let e = ErrorHandlingUtils::application_error("search event error", None);
                        return Err(Box::new(e));
                    }
                }
            },
            Err(e) => return Err(Box::new(e)),
        };

        let mut users = self.users.write().await;
        users.insert(
            *user.get_id().inner(),
            User {
                id: user.get_id().clone(),
                role: user.get_role(),
                _tg_account: user.get_tg_account().clone(),
            },
        );
        if let Some(user) = users.get(user.get_id().inner()) {
            // if let Some(registered_tg_username) = &user.tg_account {
            // if registered_tg_username != username {
            //     return Ok(OTPResponse {
            //         success: false,
            //         message: "Telegram username doesn't match registered username".to_string(),
            //     });
            // }

            match self
                .telegram_service
                .send_otp(tg_account, user.id.clone(), user.role)
                .await
            {
                Ok(_) => Ok(OTPResponse {
                    success: true,
                    message: format!("OTP sent to {}", tg_account_raw),
                }),
                Err(e) => Ok(OTPResponse {
                    success: false,
                    message: format!("Failed to send OTP: {}", e),
                }),
            }
            // } else {
            //     Ok(OTPResponse {
            //         success: false,
            //         message: "No Telegram username registered for this user".to_string(),
            //     })
            // }
        } else {
            Ok(OTPResponse {
                success: false,
                message: "User not found".to_string(),
            })
        }
    }

    pub async fn login(
        &self,
        raw_username: &str,
        otp_code: &str,
    ) -> Result<Option<LoginResponse>, Box<dyn std::error::Error>> {
        let tg_account = TgAccount::new(format!("@{}", raw_username).as_str()).map_err(|e| {
            ErrorHandlingUtils::application_error(format!("{}", e).as_str(), Some(Box::new(e)))
        })?;

        match self
            .telegram_service
            .verify_otp(&tg_account, otp_code)
            .await
        {
            Ok(Some((user_id, user_role))) => {
                match self.jwt_service.generate_token(user_id.clone(), user_role) {
                    Ok(token) => Ok(Some(LoginResponse {
                        token,
                        user_id: *user_id.inner(),
                    })),
                    Err(_) => Ok(None),
                }
            }
            Ok(None) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn verify_token(&self, token: &str) -> Result<(UserID<i32>, UserRole), ApiError> {
        self.jwt_service.extract_user_info_from_token(token)
    }

    // // Method to get user by Telegram username
    // pub async fn get_user_by_telegram_username(&self, telegram_username: &str) -> Option<User> {
    //     let users = self.users.read().await;
    //     users
    //         .values()
    //         .find(|user| user.telegram_username.as_ref() == Some(&telegram_username.to_string()))
    //         .cloned()
    // }
}
