use domain::entities::identifiers::UserID;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use teloxide::prelude::*; // utils::command::BotCommands};
use tokio::sync::RwLock;
use tracing::debug;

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
    pub created_at: chrono::DateTime<chrono::Utc>,
}

// #[derive(Debug, Serialize, Deserialize)]
// struct TelegramUser {
//     id: i64,
//     username: Option<String>,
//     first_name: String,
// }

impl TelegramOTPService {
    pub async fn new(bot_token: String, tg_server: String) -> Self {
        let bot = Bot::new(bot_token).set_api_url((tg_server.as_str()).try_into().unwrap());

        let test_user_name = std::env::var("TEST_USER_NAME").unwrap();
        let test_user_chat_id_raw = std::env::var("TEST_USER_CHAT_ID").unwrap();
        let test_user_chat_id = i64::from_str_radix(test_user_chat_id_raw.as_str(), 10).unwrap();
        let test_user_tg_account = TgAccount::new(&test_user_name).unwrap();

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

    // pub async fn fill_usernames(&self) {
    //     let mut dialogs = self.bot.get_dialogs().await.expect("Failed to get dialogs");

    //     while let Some((chat, _)) = dialogs.next().await.expect("Failed to get next dialog") {
    //         processed_chats += 1;
    //         log::info!(
    //             "Processing chat: {} (ID: {})",
    //             get_chat_name(&chat),
    //             chat.id
    //         );

    //         // Get chat history
    //         if let Ok(messages) = bot.get_chat_history(chat.id).await {
    //             let mut message_count = 0;

    //             for message in messages {
    //                 message_count += 1;

    //                 // Extract username from message sender
    //                 if let Some(user) = message.from() {
    //                     if let Some(username) = &user.username {
    //                         all_usernames.insert(username.clone());
    //                         log::debug!("Found username: @{}", username);
    //                     }
    //                 }

    //                 // Also check for forwarded messages
    //                 if let Some(forward_from) = message.forward_from() {
    //                     if let Some(username) = &forward_from.username {
    //                         all_usernames.insert(username.clone());
    //                         log::debug!("Found forwarded username: @{}", username);
    //                     }
    //                 }

    //                 // Check message replies
    //                 if let Some(reply_to_message) = message.reply_to_message() {
    //                     if let Some(user) = reply_to_message.from() {
    //                         if let Some(username) = &user.username {
    //                             all_usernames.insert(username.clone());
    //                             log::debug!("Found reply username: @{}", username);
    //                         }
    //                     }
    //                 }
    //             }

    //             log::info!(
    //                 "Processed {} messages in chat '{}'",
    //                 message_count,
    //                 get_chat_name(&chat)
    //             );
    //         } else {
    //             log::warn!("Failed to get history for chat: {}", get_chat_name(&chat));
    //         }
    //     }
    // }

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

        let chat_id = self
            .get_chat_id_by_username(&tg_account)
            .await
            .ok_or_else(|| format!("No chat_id found for username: '{}'", tg_account.0))?;

        println!("chat_id: {}", chat_id);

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

        println!("message: {}", message);

        self.bot
            .send_message(ChatId(chat_id), &message)
            .parse_mode(teloxide::types::ParseMode::MarkdownV2)
            .await?;

        debug!("pending_otp: {}", otp_code);

        let pending_otp = PendingOTP {
            user_id,
            user_role,
            tg_account: tg_account.clone(),
            otp_code: otp_code.clone(),
            created_at: chrono::Utc::now(),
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
    ) -> Result<Option<(UserID<i32>, UserRole)>, Box<dyn std::error::Error>> {
        let pending_otp_option = if let Some(otp_request_id) = otp_request_id.as_ref() {
            let pending_otps_tests = self.pending_otps_tests.read().await;
            pending_otps_tests.get(otp_request_id).cloned()
        } else {
            let pending_otps = self.pending_otps.read().await;
            pending_otps.get(tg_account).cloned()
        };

        if let Some(pending_otp) = pending_otp_option {
            let now = chrono::Utc::now();
            let duration = now - pending_otp.created_at;

            if duration.num_minutes() > 5 {
                self.remove_otp(tg_account, otp_request_id.as_ref()).await;
                return Ok(None);
            }

            if pending_otp.otp_code == otp_code {
                let user_id = pending_otp.user_id.clone();
                let user_role = pending_otp.user_role.clone();
                self.remove_otp(tg_account, otp_request_id.as_ref()).await;
                return Ok(Some((user_id, user_role)));
            } else {
            }
        }

        Ok(None)
    }

    pub async fn remove_otp(&self, tg_account: &TgAccount, otp_request_id: Option<&String>) {
        if let Some(otp_request_id) = otp_request_id {
            let mut pending_otps_tests = self.pending_otps_tests.write().await;
            pending_otps_tests.remove(otp_request_id)
        } else {
            let mut pending_otps = self.pending_otps.write().await;
            pending_otps.remove(tg_account)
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
        // bot.tim
        let service = self.clone();

        // let (shutdown_sender, shutdown_receiver) = tokio::sync::oneshot::channel();

        // tokio::spawn(async move {
        let handler = Update::filter_message().endpoint(
            |_bot: Bot, msg: Message, service: TelegramOTPService| async move {
                if let Some(text) = msg.text() {
                    if text == "/start" {
                        if let Err(e) = service.handle_bot_start(&msg).await {
                            log::error!("Error handling start command: {}", e);
                        }
                    }
                }
                // sleep(Duration::from_secs(1)).await;
                respond(())
            },
        );

        // use teloxide::update_listeners::polling_default;

        // let listener = teloxide::update_listeners::polling_default(bot.clone()).await;
        // .bot(bot.clone())
        // .timeout(Duration::from_secs(15)) // 15 seconds between requests
        // .build();

        Dispatcher::builder(bot, handler)
            .dependencies(dptree::deps![service])
            // .enable_ctrlc_handler()
            .build()
            // .listener(
            //     teloxide::listeners::polling::PollingListener::builder()
            //         .bot(bot.clone())
            //         .timeout(Duration::from_secs(1))  // 30 second delay
            //         .build()
            // )
            // .dispatch_with_listener(
            //     listener,
            //     LoggingErrorHandler::with_custom_text("Polling error"),
            // )
            .dispatch()
            .await;

        // Dispatcher::builder(bot, handler)
        //     .dependencies(dptree::deps![service])
        //     // .enable_ctrlc_handler()
        //     .build()
        //     .shut(async {
        //         shutdown_receiver.await.ok();
        //     })
        //     .dispatch()
        //     .await;

        // dispatcher
        //     .dispatch_with_listener(ctrl_c, LoggingErrorHandler::new())
        //     .await;
        // })
        // .await
        // .ok();
    }

    fn generate_otp() -> String {
        let mut rng = rand::rng();
        format!("{:04}", rng.random_range(0..10000))
    }
}
