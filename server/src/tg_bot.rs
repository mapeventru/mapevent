use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::*; // utils::command::BotCommands};
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct TelegramOTPService {
    bot: Bot,
    pending_otps: Arc<RwLock<HashMap<String, PendingOTP>>>,
    user_chat_mapping: Arc<RwLock<HashMap<String, i64>>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PendingOTP {
    pub user_id: i32,
    pub username: String,
    pub otp_code: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TelegramUser {
    id: i64,
    username: Option<String>,
    first_name: String,
}

impl TelegramOTPService {
    pub fn new(bot_token: String) -> Self {
        let bot = Bot::new(bot_token);

        Self {
            bot,
            pending_otps: Arc::new(RwLock::new(HashMap::new())),
            user_chat_mapping: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // pub async fn resolve_username_to_chat_id(
    //     &self,
    //     username: &str,
    // ) -> Result<i64, Box<dyn std::error::Error>> {
    //     let username = username.trim_start_matches('@');

    //     if let Some(&chat_id) = self.user_chat_mapping.read().await.get(username) {
    //         return Ok(chat_id);
    //     }

    //     Err("User chat_id not found. User must start the bot first.".into())
    // }

    pub async fn register_user_chat_id(&self, username: &str, chat_id: i64) {
        let username = username.trim_start_matches('@').to_lowercase();
        self.user_chat_mapping
            .write()
            .await
            .insert(username, chat_id);
    }

    pub async fn get_chat_id_by_username(&self, username: &str) -> Option<i64> {
        let username = username.trim_start_matches('@').to_lowercase();
        self.user_chat_mapping.read().await.get(&username).copied()
    }

    pub async fn send_otp(
        &self,
        username: &str,
        user_id: i32,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let username = username.trim_start_matches('@').to_lowercase();
        let otp_code = Self::generate_otp();

        let chat_id = self
            .get_chat_id_by_username(&username)
            .await
            .ok_or_else(|| format!("No chat_id found for username: {}", username))?;

        let message = format!(
            "Your login OTP code is: `{}`\n\nThis code will expire in 5 minutes\\.",
            otp_code
        );

        self.bot
            .send_message(ChatId(chat_id), &message)
            .parse_mode(teloxide::types::ParseMode::MarkdownV2)
            .await?;

        let pending_otp = PendingOTP {
            user_id,
            username: username.clone(),
            otp_code: otp_code.clone(),
            created_at: chrono::Utc::now(),
        };

        self.pending_otps
            .write()
            .await
            .insert(username, pending_otp);

        Ok(otp_code)
    }

    pub async fn verify_otp(
        &self,
        username: &str,
        otp_code: &str,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>> {
        let username = username.trim_start_matches('@').to_lowercase();
        let mut pending_otps = self.pending_otps.write().await;

        if let Some(pending_otp) = pending_otps.get(&username) {
            let now = chrono::Utc::now();
            let duration = now - pending_otp.created_at;

            if duration.num_minutes() > 5 {
                pending_otps.remove(&username);
                return Ok(None);
            }

            if pending_otp.otp_code == otp_code {
                let user_id = pending_otp.user_id.clone();
                pending_otps.remove(&username);
                return Ok(Some(user_id));
            }
        }

        Ok(None)
    }

    pub async fn handle_bot_start(&self, msg: &Message) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(user) = &msg.from {
            let chat_id = msg.chat.id.0;

            if let Some(username) = &user.username {
                self.register_user_chat_id(username, chat_id).await;

                let welcome_message = format!(
                    "Welcome, {}! \n\nYou can now use your username (@{}) to request OTP codes.",
                    user.first_name, username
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

        tokio::spawn(async move {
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
                .enable_ctrlc_handler()
                .build()
                .dispatch()
                .await;
        });
    }

    fn generate_otp() -> String {
        let mut rng = rand::rng();
        format!("{:04}", rng.random_range(0..10000))
    }
}
