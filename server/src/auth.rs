// src/auth.rs
use crate::jwt::JWTService;
use crate::tg_bot::TelegramOTPService;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String, // Changed from chat_id to username
    pub otp_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OTPRequest {
    pub username: String, // Changed from chat_id to username
    pub user_id: String,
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
    users: Arc<RwLock<HashMap<String, User>>>,
}

#[derive(Clone)]
struct User {
    pub id: String,
    pub username: String,
    pub telegram_username: Option<String>, // Store Telegram username instead of chat_id
}

impl AuthService {
    pub fn new(jwt_service: JWTService, telegram_service: TelegramOTPService) -> Self {
        let mut users = HashMap::new();
        // Add some sample users
        users.insert(
            "user1".to_string(),
            User {
                id: "user1".to_string(),
                username: "noojeetso".to_string(),
                telegram_username: Some("noojeetso".to_string()), // Replace with actual Telegram usernames
            },
        );

        Self {
            jwt_service: Arc::new(jwt_service),
            telegram_service: Arc::new(telegram_service),
            users: Arc::new(RwLock::new(users)),
        }
    }

    pub async fn request_otp(
        &self,
        username: &str,
        user_id: &str,
    ) -> Result<OTPResponse, Box<dyn std::error::Error>> {
        let users = self.users.read().await;

        if let Some(user) = users.get(user_id) {
            // Check if the provided username matches the user's registered Telegram username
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
            Ok(Some(user_id)) => match self.jwt_service.generate_token(&user_id) {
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

    // Helper method to add users (for testing/demo)
    pub async fn add_user(
        &self,
        user_id: String,
        username: String,
        telegram_username: Option<String>,
    ) {
        let mut users = self.users.write().await;
        users.insert(
            user_id.clone(),
            User {
                id: user_id,
                username,
                telegram_username,
            },
        );
    }

    // Method to get user by Telegram username
    pub async fn get_user_by_telegram_username(&self, telegram_username: &str) -> Option<User> {
        let users = self.users.read().await;
        users
            .values()
            .find(|user| user.telegram_username.as_ref() == Some(&telegram_username.to_string()))
            .cloned()
    }
}
