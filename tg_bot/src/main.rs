use anyhow;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::find_user_by_tg_account_use_case::FindUserByTgAccountUseCase;
use chrono::{DateTime, Utc};
use domain::dto::requests::user::UserCreationRequest;
use domain::entities::tg_account::TgAccount;
use infrastructure::logging::logger::LogLogger;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use log::{debug, info};
use sea_orm::ConnectOptions;
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Duration};
use teloxide::{dispatching::dialogue::InMemStorage, prelude::*, types::User};
use tokio::time::sleep;
use uuid::Uuid;

mod button_handler;
use button_handler::handle_callback;

mod handlers;
use handlers::{
    confirm_details, receive_category, receive_description, receive_end_datetime, receive_location,
    receive_start_datetime, receive_title, start,
};

#[derive(Clone, Default, Serialize, Deserialize)]
pub enum State {
    #[default]
    Start,
    ChooseAction {
        request_id: Uuid,
        user_id: i32,
    },
    ReceiveTitle {
        request_id: Uuid,
        user_id: i32,
    },
    ReceiveDescription {
        request_id: Uuid,
        user_id: i32,
        title: String,
    },
    ReceiveLocation {
        request_id: Uuid,
        user_id: i32,
        title: String,
        description: String,
    },
    ReceiveCategory {
        request_id: Uuid,
        user_id: i32,
        title: String,
        description: String,
        location: String,
    },
    ReceiveStartDateTime {
        request_id: Uuid,
        user_id: i32,
        title: String,
        description: String,
        location: String,
        category_ids: Vec<i32>,
    },
    ReceiveEndDateTime {
        request_id: Uuid,
        user_id: i32,
        title: String,
        description: String,
        location: String,
        category_ids: Vec<i32>,
        start_datetime: DateTime<Utc>,
    },
    ConfirmDetails {
        request_id: Uuid,
        user_id: i32,
        title: String,
        description: String,
        location: String,
        category_ids: Vec<i32>,
        start_datetime: DateTime<Utc>,
        end_datetime: DateTime<Utc>,
    },
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    pretty_env_logger::init();
    info!("starting mapevent tg_bot...");
    let db_url = std::env::var("DATABASE_URL").unwrap();
    debug!("connecting to db...");
    let conn = get_sea_orm_connection(&db_url).await.unwrap();
    debug!("connected to db!");

    let bot = Bot::from_env();

    let handler = dptree::entry()
        .branch(
            Update::filter_message()
                .enter_dialogue::<Message, InMemStorage<State>, State>()
                .branch(dptree::case![State::Start].endpoint(start))
                .branch(
                    dptree::case![State::ReceiveTitle {
                        request_id,
                        user_id
                    }]
                    .endpoint(receive_title),
                )
                .branch(
                    dptree::case![State::ReceiveDescription {
                        request_id,
                        user_id,
                        title
                    }]
                    .endpoint(receive_description),
                )
                .branch(
                    dptree::case![State::ReceiveLocation {
                        request_id,
                        user_id,
                        title,
                        description
                    }]
                    .endpoint(receive_location),
                )
                .branch(
                    dptree::case![State::ReceiveCategory {
                        request_id,
                        user_id,
                        title,
                        description,
                        location
                    }]
                    .endpoint(receive_category),
                )
                .branch(
                    dptree::case![State::ReceiveStartDateTime {
                        request_id,
                        user_id,
                        title,
                        description,
                        location,
                        category_ids
                    }]
                    .endpoint(receive_start_datetime),
                )
                .branch(
                    dptree::case![State::ReceiveEndDateTime {
                        request_id,
                        user_id,
                        title,
                        description,
                        location,
                        category_ids,
                        start_datetime
                    }]
                    .endpoint(receive_end_datetime),
                )
                .branch(
                    dptree::case![State::ConfirmDetails {
                        request_id,
                        user_id,
                        title,
                        description,
                        location,
                        category_ids,
                        start_datetime,
                        end_datetime
                    }]
                    .endpoint(confirm_details),
                ),
        )
        .branch(
            Update::filter_callback_query()
                .enter_dialogue::<CallbackQuery, InMemStorage<State>, State>()
                .branch(
                    dptree::case![State::ChooseAction {
                        request_id,
                        user_id
                    }]
                    .endpoint(handle_callback),
                ),
        );

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![InMemStorage::<State>::new(), Arc::new(conn)])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

pub async fn get_or_create_user_id(
    request_id: Uuid,
    conn: Arc<sea_orm::DatabaseConnection>,
    user: &User,
) -> Result<i32, &'static str> {
    let user_repo = SeaormUserRepository::new((*conn).clone());
    let logger = LogLogger::new(100).unwrap();

    let username = match &user.username {
        Some(username) => username,
        None => {
            return Err("Sorry, can't retrieve a username :(");
        }
    };
    let tg_account = match TgAccount::new(&format!("@{}", username)) {
        Ok(tg_account) => tg_account,
        Err(_) => {
            return Err("Incorrect tg username... how even... :(");
        }
    };

    let find_use_case = FindUserByTgAccountUseCase::new(&user_repo, &logger);

    let mut tried_to_create: bool = false;
    let user = loop {
        let user_find_results = match find_use_case.execute(request_id, tg_account.clone()).await {
            Ok(user_find_results) => user_find_results,
            Err(_) => {
                return Err("Can't find user, sorry... :(");
            }
        };

        match user_find_results {
            Some(user) => break user,
            None => {
                let create_use_case = CreateUserUseCase::new(&user_repo, &logger);
                let request = UserCreationRequest::new(
                    "No last name".to_owned(),
                    user.first_name.clone(),
                    None,
                    None,
                    tg_account.0.clone(),
                );
                let creation_result = create_use_case.execute(request_id, request).await;
                match creation_result {
                    Ok(_) => (),
                    Err(_) => {
                        return Err("Can't create user, sorry... :(");
                    }
                }
            }
        };

        if tried_to_create {
            return Err("Can't find user, even after creation (actually, this is a server bug), sorry... :(");
        }

        tried_to_create = true;
    };

    Ok(*user.get_id().inner())
}

pub async fn get_sea_orm_connection(
    connection_string: &str,
) -> anyhow::Result<sea_orm::DatabaseConnection> {
    let mut retries = 5;
    while retries > 0 {
        let mut opt = ConnectOptions::new(connection_string.to_owned());
        opt.max_connections(100)
            .min_connections(10)
            .connect_timeout(Duration::from_secs(5))
            .acquire_timeout(std::time::Duration::from_secs(10))
            .sqlx_logging(true);

        match sea_orm::Database::connect(opt).await {
            Ok(db) => return Ok(db),
            Err(e) => {
                log::warn!("Failed to connect to DB (retries left: {}): {}", retries, e);
                retries -= 1;
                sleep(Duration::from_secs(2)).await;
            }
        }
    }
    Err(anyhow::anyhow!("Exhausted retries for DB connection"))
}
