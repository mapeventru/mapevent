use crate::State;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::interfaces::AbstractUseCase;
use chrono::{DateTime, Utc};
use domain::dto::requests::event::EventCreationRequest;
use infrastructure::logging::logger::LogLogger;
use infrastructure::repositories::seaorm::seaorm_event_repository::SeaormEventRepository;
use log::info;
use std::sync::Arc;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use teloxide::{dispatching::dialogue::InMemStorage, prelude::*};
use uuid::Uuid;

pub type MyDialogue = Dialogue<State, InMemStorage<State>>;
pub type HandlerResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

use crate::get_or_create_user_id;

pub async fn start(
    bot: Bot,
    dialogue: MyDialogue,
    msg: Message,
    conn: Arc<sea_orm::DatabaseConnection>,
) -> HandlerResult {
    let request_id = Uuid::new_v4();

    let keyboard = InlineKeyboardMarkup::new(vec![vec![
        InlineKeyboardButton::callback("Добавить мероприятие", "add_event"),
        InlineKeyboardButton::callback(
            "Подать заявку на получение роли создателя",
            "creator_request",
        ),
    ]]);

    let user = {
        match msg.from {
            Some(user) => user,
            None => {
                bot.send_message(msg.chat.id, "Can't get user info... :(")
                    .await?;
                return Ok(());
            }
        }
    };

    info!("tg_request_id: {}, user: {:#?}", request_id, user);

    let user_id = match get_or_create_user_id(request_id, conn, &user).await {
        Ok(uid) => uid,
        Err(err_msg) => {
            bot.send_message(msg.chat.id, err_msg).await?;
            return Ok(());
        }
    };

    dialogue
        .update(State::ChooseAction {
            request_id,
            user_id,
        })
        .await?;

    bot.send_message(msg.chat.id, "Что бы вы хотели сделать?")
        .reply_markup(keyboard)
        .await?;

    Ok(())
}

pub async fn receive_title(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id): (Uuid, i32),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(title) => {
            bot.send_message(msg.chat.id, "Теперь предоставьте описание мероприятия")
                .await?;
            dialogue
                .update(State::ReceiveDescription {
                    request_id,
                    user_id,
                    title: title.to_string(),
                })
                .await?;
        }
        None => {
            bot.send_message(
                msg.chat.id,
                "Пожалуйста, отправьте заголовок мероприятия текстом",
            )
            .await?;
        }
    }
    Ok(())
}

pub async fn receive_description(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id, title): (Uuid, i32, String),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(description) => {
            bot.send_message(
                msg.chat.id,
                "В каком месте будет проходить мероприятие? Введите адрес",
            )
            .await?;
            dialogue
                .update(State::ReceiveLocation {
                    request_id,
                    user_id,
                    title,
                    description: description.to_string(),
                })
                .await?;
        }
        None => {
            bot.send_message(
                msg.chat.id,
                "Пожалуйста, отправьте описание мероприятия текстом",
            )
            .await?;
        }
    }
    Ok(())
}

pub async fn receive_location(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id, title, description): (Uuid, i32, String, String),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(location) => {
            bot.send_message(
                msg.chat.id,
                "Введите ID категорий мероприятия через запятую (т.е. 1,2,3):",
            )
            .await?;
            dialogue
                .update(State::ReceiveCategory {
                    request_id,
                    user_id,
                    title,
                    description,
                    location: location.to_string(),
                })
                .await?;
        }
        None => {
            bot.send_message(msg.chat.id, "Пожалуйста, отправьте адрес локации текстом")
                .await?;
        }
    }
    Ok(())
}

pub async fn receive_category(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id, title, description, location): (Uuid, i32, String, String, String),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(categories) => {
            let category_ids: Vec<i32> = categories
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect();

            if category_ids.is_empty() {
                bot.send_message(
                    msg.chat.id,
                    "Пожалуйста, предоставьте хотя бы один ID категории",
                )
                .await?;
                return Ok(());
            }

            bot.send_message(
                msg.chat.id,
                "Введите время начала мероприятия (Пожалуйста, используйте формат: YYYY-MM-DD HH:MM)",
            )
            .await?;
            dialogue
                .update(State::ReceiveStartDateTime {
                    request_id,
                    user_id,
                    title,
                    description,
                    location,
                    category_ids,
                })
                .await?;
        }
        None => {
            bot.send_message(msg.chat.id, "Пожалуйста, отправьте категории текстом")
                .await?;
        }
    }
    Ok(())
}

pub async fn receive_start_datetime(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id, title, description, location, category_ids): (
        Uuid,
        i32,
        String,
        String,
        String,
        Vec<i32>,
    ),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(datetime_str) => {
            info!("start datetime_str: {}", datetime_str);
            match DateTime::parse_from_str(&format!("{} +0000", datetime_str), "%Y-%m-%d %H:%M %z")
            {
                Ok(datetime) => {
                    let utc_datetime = datetime.with_timezone(&Utc);
                    bot.send_message(
                        msg.chat.id,
                        "Введите время конца мероприятия (Пожалуйста, используйте формат: YYYY-MM-DD HH:MM)",
                    )
                    .await?;
                    info!("start datetime: {}", datetime);
                    dialogue
                        .update(State::ReceiveEndDateTime {
                            request_id,
                            user_id,
                            title,
                            description,
                            location,
                            category_ids,
                            start_datetime: utc_datetime,
                        })
                        .await?;
                }
                Err(_) => {
                    bot.send_message(
                        msg.chat.id,
                        "Неверный формат. Пожалуйста, используйте: YYYY-MM-DD HH:MM",
                    )
                    .await?;
                }
            }
        }
        None => {
            bot.send_message(msg.chat.id, "Пожалуйста, отправьте время начала текстом")
                .await?;
        }
    }
    Ok(())
}

pub async fn receive_end_datetime(
    bot: Bot,
    dialogue: MyDialogue,
    (request_id, user_id, title, description, location, category_ids, start_datetime): (
        Uuid,
        i32,
        String,
        String,
        String,
        Vec<i32>,
        DateTime<Utc>,
    ),
    msg: Message,
) -> HandlerResult {
    match msg.text() {
        Some(datetime_str) => {
            info!("end datetime_str: {}", datetime_str);
            match DateTime::parse_from_str(&format!("{} +0000", datetime_str), "%Y-%m-%d %H:%M %z")
            {
                Ok(datetime) => {
                    let utc_datetime = datetime.with_timezone(&Utc);
                    info!("end datetime: {}", datetime);

                    if utc_datetime <= start_datetime {
                        bot.send_message(
                            msg.chat.id,
                            "Время окончания должно быть позже времени начала",
                        )
                        .await?;
                        return Ok(());
                    }

                    let confirmation_message = format!(
                        "Пожалуйста, подтвердите информацию о мероприятии:\n\n\
                        *Заголовок*: {}\n\
                        *Описание*: {}\n\
                        *Адрес*: {}\n\
                        *ID категорий*: {:?}\n\
                        *Время начала*: {}\n\
                        *Время окончания*: {}\n\n\
                        Введите /confirm для создания мероприятия или /cancel для отмены",
                        title, description, location, category_ids, start_datetime, utc_datetime
                    )
                    .replace('-', "\\-")
                    .replace('.', "\\");

                    info!("confirmation_message: {}", confirmation_message);

                    bot.send_message(msg.chat.id, confirmation_message)
                        // .parse_mode(ParseMode::MarkdownV2)
                        .await?;

                    dialogue
                        .update(State::ConfirmDetails {
                            request_id,
                            user_id,
                            title,
                            description,
                            location,
                            category_ids,
                            start_datetime,
                            end_datetime: utc_datetime,
                        })
                        .await?;
                }
                Err(_) => {
                    bot.send_message(
                        msg.chat.id,
                        "Неверный формат. Пожалуйста, используйте: YYYY-MM-DD HH:MM",
                    )
                    .await?;
                }
            }
        }
        None => {
            bot.send_message(msg.chat.id, "Пожалуйста, отправьте время конца текстом")
                .await?;
        }
    }
    Ok(())
}

#[allow(clippy::type_complexity)]
pub async fn confirm_details(
    bot: Bot,
    dialogue: MyDialogue,
    msg: Message,
    event_details: (
        Uuid,
        i32,
        String,
        String,
        String,
        Vec<i32>,
        DateTime<Utc>,
        DateTime<Utc>,
    ),
    conn: Arc<sea_orm::DatabaseConnection>,
) -> HandlerResult {
    if let Some(text) = msg.text() {
        if text == "/confirm" {
            let (
                request_id,
                user_id,
                title,
                description,
                _location,
                category_ids,
                start_datetime,
                end_datetime,
            ) = event_details;

            let request = EventCreationRequest::new(
                title,
                description,
                user_id.to_string(),
                "0".to_owned(),
                "0".to_owned(),
                category_ids.iter().map(|el| el.to_string()).collect(),
                "0".to_owned(),
                "0".to_owned(),
                start_datetime.to_rfc3339(),
                end_datetime.to_rfc3339(),
                "/".to_owned(),
            );

            let repository = SeaormEventRepository::new((*conn).clone());
            let logger = LogLogger::new(100).unwrap();
            let create_event_use_case = CreateEventUseCase::new(&repository, &logger);
            _ = create_event_use_case.execute(request_id, request).await;
            // match event_creation_result {
            //     Ok(_) => {}
            //     Err(_) => (),
            // }

            bot.send_message(
                msg.chat.id,
                "Мероприятие создано!. Введите /start для новых действий",
            )
            .await?;
            dialogue.exit().await?;
        } else if text == "/cancel" {
            bot.send_message(
                msg.chat.id,
                "Отмена создания мероприятия. Введите /start для новых действий",
            )
            .await?;
            dialogue.exit().await?;
        }
    }
    Ok(())
}
