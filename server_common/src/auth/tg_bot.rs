use chrono::{DateTime, Utc};
use domain::entities::identifiers::UserID;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::UserRole;
use domain::errors::{ApiError, ErrorHandlingUtils};
// use log::error;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::*;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct TelegramOTPService {
    bot: Bot,
    pending_otps: Arc<RwLock<HashMap<TgAccount, PendingOTP>>>,
    pending_otps_tests: Arc<RwLock<HashMap<String, PendingOTP>>>,
    user_chat_mapping: Arc<RwLock<HashMap<TgAccount, i64>>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PendingOTP {
    pub user_id: UserID<i32>,
    pub user_role: UserRole,
    pub tg_account: TgAccount,
    pub otp_code: String,
    pub created_at: DateTime<Utc>,
}

impl TelegramOTPService {
    pub async fn new(bot_token: String, tg_server: String) -> Self {
        let bot = Bot::new(bot_token)
            .set_api_url((tg_server.as_str()).try_into().expect("Can't setup bot"));

        let test_user_name = std::env::var("TEST_USER_NAME").expect("TEST_USER_NAME should be set");
        let test_user_chat_id_raw =
            std::env::var("TEST_USER_CHAT_ID").expect("TEST_USER_CHAT_ID should be set");
        // let test_user_chat_id = i64::from_str_radix(test_user_chat_id_raw.as_str(), 10).unwrap();
        let test_user_chat_id = test_user_chat_id_raw
            .parse::<i64>()
            .expect("TEST_USER_CHAT_ID should be integer");
        let test_user_tg_account =
            TgAccount::new(&test_user_name).expect("TEST_USER_NAME is invalid");

        let service = Self {
            bot,
            pending_otps: Arc::new(RwLock::new(HashMap::new())),
            pending_otps_tests: Arc::new(RwLock::new(HashMap::new())),
            user_chat_mapping: Arc::new(RwLock::new(HashMap::new())),
        };

        service
            .register_user_chat_id(&test_user_tg_account, test_user_chat_id)
            .await;

        service
    }

    pub async fn register_user_chat_id(&self, tg_account: &TgAccount, chat_id: i64) {
        self.user_chat_mapping
            .write()
            .await
            .insert(tg_account.clone(), chat_id);
    }

    pub async fn get_chat_id_by_username(&self, tg_account: &TgAccount) -> Option<i64> {
        self.user_chat_mapping.read().await.get(tg_account).copied()
    }

    pub async fn send_otp(
        &self,
        tg_account: TgAccount,
        user_id: UserID<i32>,
        user_role: UserRole,
        otp_request_id: Option<String>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let otp_code = Self::generate_otp();
        // let otp_code = "1234".to_owned();

        let chat_id = self
            .get_chat_id_by_username(&tg_account)
            .await
            .ok_or_else(|| format!("No chat_id found for username: '{}'", tg_account.0))?;

        let message = if let Some(otp_request_id) = &otp_request_id {
            format!(
                "request\\-id \\[{}\\]; otp: `{}`\n\nThis code will expire in 5 minutes\\.",
                otp_request_id.replace("-", "\\-"),
                otp_code
            )
        } else {
            format!(
                "Your login OTP code is: `{}`\n\nThis code will expire in 5 minutes\\.",
                otp_code
            )
        };

        self.bot
            .send_message(ChatId(chat_id), &message)
            .parse_mode(teloxide::types::ParseMode::MarkdownV2)
            .await?;

        let pending_otp = PendingOTP {
            user_id,
            user_role,
            tg_account: tg_account.clone(),
            otp_code: otp_code.clone(),
            created_at: Utc::now(),
        };

        if let Some(otp_request_id) = otp_request_id {
            self.pending_otps_tests
                .write()
                .await
                .insert(otp_request_id, pending_otp);
        } else {
            self.pending_otps
                .write()
                .await
                .insert(tg_account, pending_otp);
        }

        Ok(otp_code)
    }

    pub async fn verify_otp(
        &self,
        tg_account: &TgAccount,
        otp_code: &str,
        otp_request_id: Option<String>,
    ) -> Result<(UserID<i32>, UserRole), ApiError> {
        let pending_otp_option = if let Some(otp_request_id) = otp_request_id.as_ref() {
            let pending_otps_tests = self.pending_otps_tests.read().await;
            pending_otps_tests.get(otp_request_id).cloned()
        } else {
            let pending_otps = self.pending_otps.read().await;
            pending_otps.get(tg_account).cloned()
        };

        let err;
        if let Some(pending_otp) = pending_otp_option {
            if pending_otp.otp_code == otp_code {
                let user_id = pending_otp.user_id.clone();
                let user_role = pending_otp.user_role;
                self.remove_otp(tg_account, otp_request_id.as_ref()).await;
                return Ok((user_id, user_role));
            } else {
                let message = "OTP mismatch";
                // error!("{}", message);
                err = ErrorHandlingUtils::forbidden_error(message);
            }
        } else {
            let message = "No OTP found :(";
            // error!("{}", message);
            err = ErrorHandlingUtils::forbidden_error(message);
        }

        Err(err)
    }

    pub async fn remove_otp(&self, tg_account: &TgAccount, otp_request_id: Option<&String>) {
        if let Some(otp_request_id) = otp_request_id {
            let mut pending_otps_tests = self.pending_otps_tests.write().await;
            pending_otps_tests.remove(otp_request_id);
        } else {
            let mut pending_otps = self.pending_otps.write().await;
            pending_otps.remove(tg_account);
        };
    }

    pub async fn handle_bot_start(&self, msg: &Message) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(tg_user) = &msg.from {
            let chat_id = msg.chat.id.0;

            if let Some(raw_username) = &tg_user.username {
                let tg_account =
                    TgAccount::new(format!("@{}", raw_username).as_str()).map_err(|e| {
                        ErrorHandlingUtils::application_error(
                            format!("{}", e).as_str(),
                            Some(Box::new(e)),
                        )
                    })?;

                self.register_user_chat_id(&tg_account, chat_id).await;

                let welcome_message = format!(
                    "Welcome! \n\nYou can now use your username ({}) to request OTP codes.",
                    tg_account.0
                );

                self.bot.send_message(msg.chat.id, welcome_message).await?;
            } else {
                self.bot
                    .send_message(
                        msg.chat.id,
                        "Please set a username in your Telegram account to use OTP authentication.",
                    )
                    .await?;
            }
        }

        Ok(())
    }

    pub async fn start_bot_listener(self) {
        let bot = self.bot.clone();
        let service = self.clone();

        let handler = Update::filter_message().endpoint(
            |_bot: Bot, msg: Message, service: TelegramOTPService| async move {
                if let Some(text) = msg.text() {
                    if text == "/start" {
                        if let Err(e) = service.handle_bot_start(&msg).await {
                            log::error!("Error handling start command: {}", e);
                        }
                    }
                }
                respond(())
            },
        );

        Dispatcher::builder(bot, handler)
            .dependencies(dptree::deps![service])
            .build()
            .dispatch()
            .await;
    }

    fn generate_otp() -> String {
        let mut rng = rand::rng();
        format!("{:04}", rng.random_range(0..10000))
    }
}
