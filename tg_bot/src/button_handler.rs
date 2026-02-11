use crate::handlers::{HandlerResult, MyDialogue};
use crate::State;
use application::use_cases::ad_agent_request::create_ad_agent_request_use_case::CreateAdAgentRequestUseCase;
use application::use_cases::interfaces::AbstractUseCase;
use domain::dto::requests::ad_agent_request::AdAgentRequestCreationRequest;
use infrastructure::logging::logger::LogLogger;
use infrastructure::repositories::seaorm::seaorm_ad_agent_request_repository::SeaormAdAgentRequestRepository;
use std::sync::Arc;
use teloxide::dispatching::dialogue::GetChatId;
use teloxide::prelude::*;
use teloxide::types::MaybeInaccessibleMessage;
use uuid::Uuid;

pub async fn handle_callback(
    bot: Bot,
    q: CallbackQuery,
    dialogue: MyDialogue,
    (request_id, user_id): (Uuid, i32),
    conn: Arc<sea_orm::DatabaseConnection>,
) -> HandlerResult {
    if let Some(data) = q.data {
        match data.as_str() {
            "add_event" => {
                if let Some(MaybeInaccessibleMessage::Regular { 0: msg }) = q.message {
                    if let Some(chat_id) = msg.chat_id() {
                        bot.send_message(chat_id, "Какой заголовок будет у мероприятия?")
                            .await?;
                        dialogue
                            .update(State::ReceiveTitle {
                                request_id,
                                user_id,
                            })
                            .await?;
                    }
                }
            }
            "creator_request" => {
                if let Some(MaybeInaccessibleMessage::Regular { 0: msg }) = q.message {
                    dialogue.update(State::Start).await?;
                    let repository = SeaormAdAgentRequestRepository::new((*conn).clone());
                    let logger = LogLogger::new(100).unwrap();
                    let create_ad_agent_request_use_case =
                        CreateAdAgentRequestUseCase::new(&repository, &logger);
                    let ad_agent_request_creation_request =
                        AdAgentRequestCreationRequest::new(user_id.to_string());

                    _ = create_ad_agent_request_use_case
                        .execute(request_id, ad_agent_request_creation_request)
                        .await;

                    if let Some(chat_id) = msg.chat_id() {
                        bot.send_message(chat_id, "Запрос отправлен!".to_string())
                            .await?;
                    }
                }
            }
            _ => {}
        }
    }

    bot.answer_callback_query(q.id).await?;

    Ok(())
}
