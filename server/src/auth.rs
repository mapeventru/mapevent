use crate::jwt::JWTService;
use crate::tg_bot::TelegramOTPService;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::tg_account::TgAccount;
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
    pub user_id: Option<i32>,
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
    pub id: i32,
    pub username: String,
    pub telegram_username: Option<String>,
}

impl AuthService {
    pub fn new(jwt_service: JWTService, telegram_service: TelegramOTPService) -> Self {
        let users = HashMap::new();
        // // Add some sample users
        // users.insert(
        //     "user1".to_string(),
        //     User {
        //         id: "user1".to_string(),
        //         username: "noojeetso".to_string(),
        //         telegram_username: Some("noojeetso".to_string()),
        //     },
        // );

        Self {
            jwt_service: Arc::new(jwt_service),
            telegram_service: Arc::new(telegram_service),
            users: Arc::new(RwLock::new(users)),
        }
    }

    pub async fn request_otp(
        &self,
        username: &str,
        user_id: i32,
        user_repo: std::sync::Arc<
            tokio::sync::RwLock<
                infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
            >,
        >,
        request_id: Uuid,
    ) -> Result<OTPResponse, Box<dyn std::error::Error>> {
        // let users = self.users.read().await;
        let repo = &*user_repo.write().await;
        let use_case = FindUserByTgAccountUseCase::new(repo, &MockLogger);

        debug!("username: {}", username);
        let tg_account = TgAccount::new(username)?;
        let res = use_case.execute(request_id, tg_account).await;
        let id = match res {
            Ok(user_option) => match user_option {
                Some(user) => *user.get_id().inner(),
                None => {
                    let use_case = CreateUserUseCase::new(repo, &MockLogger);
                    let user_creation_request = UserCreationRequest::new(
                        username.to_owned(),
                        username.to_owned(),
                        None,
                        None,
                        username.to_owned(),
                    );
                    let creation_result = use_case.execute(request_id, user_creation_request).await;
                    let new_id = match creation_result {
                        Ok(new_id) => new_id,
                        Err(e) => return Err(Box::new(e)),
                    };
                    *new_id.inner()
                }
            },
            Err(e) => return Err(Box::new(e)),
        };
        let mut users = self.users.write().await;
        users.insert(
            id,
            User {
                id,
                username: username.to_string(),
                telegram_username: Some(username.to_string()),
            },
        );
        if let Some(user) = users.get(&user_id) {
            if let Some(registered_tg_username) = &user.telegram_username {
                if registered_tg_username != username {
                    return Ok(OTPResponse {
                        success: false,
                        message: "Telegram username doesn't match registered username".to_string(),
                    });
                }

                match self.telegram_service.send_otp(username, user_id).await {
                    Ok(_) => Ok(OTPResponse {
                        success: true,
                        message: format!("OTP sent to @{}", username),
                    }),
                    Err(e) => Ok(OTPResponse {
                        success: false,
                        message: format!("Failed to send OTP: {}", e),
                    }),
                }
            } else {
                Ok(OTPResponse {
                    success: false,
                    message: "No Telegram username registered for this user".to_string(),
                })
            }
        } else {
            Ok(OTPResponse {
                success: false,
                message: "User not found".to_string(),
            })
        }
    }

    pub async fn login(
        &self,
        username: &str,
        otp_code: &str,
    ) -> Result<Option<LoginResponse>, Box<dyn std::error::Error>> {
        match self.telegram_service.verify_otp(username, otp_code).await {
            Ok(Some(user_id)) => match self.jwt_service.generate_token(user_id) {
                Ok(token) => Ok(Some(LoginResponse { token, user_id })),
                Err(_) => Ok(None),
            },
            Ok(None) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn verify_token(&self, token: &str) -> Result<String, crate::jwt::JWTError> {
        self.jwt_service.extract_user_id_from_token(token)
    }
    pub async fn add_user(
        &self,
        user_id: i32,
        username: String,
        telegram_username: Option<String>,
    ) {
        let mut users = self.users.write().await;
        users.insert(
            user_id,
            User {
                id: user_id,
                username,
                telegram_username,
            },
        );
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
