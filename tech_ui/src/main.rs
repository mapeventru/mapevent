use anyhow::Result;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::event::find_event_use_case::FindEventUseCase;
// use application::use_cases::event::publish_event_use_case::PublishEventUseCase;
use application::use_cases::event::remove_event_use_case::RemoveEventUseCase;
use application::use_cases::event::search_events_use_case::SearchEventsUseCase;
use application::use_cases::event::withdraw_event_use_case::WithdrawEventUseCase;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::location::create_location_use_case::CreateLocationUseCase;
use application::use_cases::location::find_location_use_case::FindLocationUseCase;
use application::use_cases::organizer::create_organizer_use_case::CreateOrganizerUseCase;
use application::use_cases::organizer::find_organizer_use_case::FindOrganizerUseCase;
use application::use_cases::subscription::create_subscription_use_case::CreateSubscriptionUseCase;
use application::use_cases::subscription::find_subscriptions_use_case::FindSubscriptionUseCase;
use application::use_cases::subscription::remove_subscription_use_case::RemoveSubscriptionUseCase;
use application::use_cases::subscription::search_subscriptions_use_case::SearchSubscriptionsUseCase;
use application::use_cases::user::create_user_use_case::CreateUserUseCase;
use application::use_cases::user::edit_user_use_case::EditUserUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use application::use_cases::user::remove_user_use_case::RemoveUserUseCase;
// use chrono::{DateTime, Utc};
use clap::{Args, Parser, Subcommand};
use database_utils::get_sea_orm_connection;
use domain::dto::commands::user::UserCreationData;
use domain::dto::requests::event::EventCreationRequest;
use domain::dto::requests::location::LocationCreationRequest;
use domain::dto::requests::organizer::OrganizerCreationRequest;
use domain::dto::requests::subscription::SubscriptionCreationRequest;
use domain::dto::requests::user::{UserCreationRequest, UserEditRequest};
use domain::entities::coordinates::{Coordinates, Latitude, Longitude};
// use domain::entities::event::{ };
use domain::entities::identifiers::{
    CategoryID, EventID, LocationID, OrganizerID, SubscriptionID, UserID,
};
use domain::entities::pagination::PaginationRequest;
use domain::entities::tg_account::TgAccount;
use domain::entities::user::{User, UserRole};
use infrastructure::logging::logger::LogLogger;
use infrastructure::repositories::seaorm::seaorm_event_repository::SeaormEventRepository;
use infrastructure::repositories::seaorm::seaorm_location_repository::SeaormLocationRepository;
use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
use infrastructure::repositories::seaorm::seaorm_subscription_repository::SeaormSubscriptionRepository;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
mod database_utils;
use log::{info, warn};
use std::collections::HashSet;
use std::env;
use uuid::Uuid;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long)]
    db_url: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

struct SystemUser {}

impl SystemUser {
    fn new() -> User<i32> {
        let creation_data = UserCreationData::new(
            None,
            None,
            None,
            None,
            TgAccount::new("@system_user").unwrap(),
        );
        User::new(UserID::new(0), creation_data)
    }
}

#[derive(Clone, Debug, Args)]
pub struct LocationFilter {
    #[arg(long)]
    pub target_location_id: i32,
}

#[derive(Clone, Debug, Args)]
pub struct EventFilter {
    #[arg(long)]
    pub datetime_filter: Option<DateTimeFilter>,
    #[arg(long)]
    pub coordinate_filter: CoordinateFilter,
    #[arg(long)]
    pub category_filter: Option<CategoryFilter>,
    #[arg(long)]
    pub location_filter: Option<LocationFilter>,
    #[arg(long)]
    pub pagination: PaginationRequest,
}

#[derive(Clone, Debug, Args)]
pub struct CategoryFilter {
    #[arg(long)]
    pub category_ids: Vec<i32>,
}

#[derive(Debug, Clone, Args)]
pub struct DateTimeFilter {
    #[arg(long)]
    pub start_datetime: String,
    #[arg(long)]
    pub end_datetime: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InnerCoordinates {
    latitude: f64,
    longitude: f64,
}

#[derive(Clone, Debug, Args)]
pub struct CoordinateFilter {
    #[arg(long)]
    pub target_coordinates: InnerCoordinates,
    #[arg(long)]
    pub distance_km: Option<f64>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    CreateUser {
        #[clap(long)]
        last_name: Option<String>,
        #[clap(long)]
        first_name: Option<String>,
        #[clap(long)]
        email: Option<String>,
        #[clap(long)]
        phone: Option<String>,
        #[clap(long)]
        tg_account: String,
    },
    FindUser {
        id: i32,
    },
    RemoveUser {
        id: i32,
    },
    InnerUserEditRequest {
        id: i32,
        role: Option<String>,
        last_name: Option<String>,
        first_name: Option<String>,
        email: Option<String>,
        phone: Option<String>,
        tg_account: Option<String>,
    },

    AdAgentCreateEvent {
        #[clap(long)]
        title: String,
        #[clap(long)]
        description: String,
        #[clap(long)]
        user_id: String,
        #[clap(long)]
        location_id: String,
        #[clap(long)]
        organizer_id: String,
        #[clap(long)]
        category_ids: Vec<String>,
        #[clap(long)]
        latitude: f64,
        #[clap(long)]
        longitude: f64,
        #[clap(long)]
        start_datetime: String,
        #[clap(long)]
        end_datetime: String,
        #[clap(long)]
        image_path: String,
    },
    UserCreateEvent {
        #[clap(long)]
        title: String,
        #[clap(long)]
        description: String,
        #[clap(long)]
        user_id: String,
        #[clap(long)]
        location_id: String,
        #[clap(long)]
        organizer_id: String,
        #[clap(long)]
        category_ids: Vec<String>,
        #[clap(long)]
        latitude: f64,
        #[clap(long)]
        longitude: f64,
        #[clap(long)]
        start_datetime: String,
        #[clap(long)]
        end_datetime: String,
        #[clap(long)]
        image_path: String,
    },
    FindEvent {
        id: i32,
    },
    // SearchEventsByCategories {
    //     // #[clap(long)]
    //     #[command(flatten)]
    //     datetime_filter: Option<DateTimeFilter>,
    //     // #[clap(long)]
    //     #[command(flatten)]
    //     coordinate_filter: CoordinateFilter,
    //     // #[clap(long)]
    //     #[command(flatten)]
    //     category_filter: Option<CategoryFilter>,
    //     // #[clap(long)]
    //     #[command(flatten)]
    //     location_filter: Option<LocationFilter>,
    //     // #[clap(long)]
    //     #[command(flatten)]
    //     pagination: PaginationRequest,
    // },
    RemoveEvent {
        id: i32,
    },
    PublishEvent {
        id: i32,
    },
    WithdrawEvent {
        id: i32,
    },

    CreateLocation {
        #[clap(long)]
        address: String,
        #[clap(long)]
        latitude: String,
        #[clap(long)]
        longitude: String,
    },
    FindLocation {
        id: i32,
    },

    CreateSubscription {
        #[clap(long)]
        category: String,
        #[clap(long)]
        user_id: String,
        #[clap(long)]
        target_id: String,
    },
    FindSubscription {
        id: i32,
    },
    SearchSubscriptions {
        user_id: i32,
    },
    RemoveSubscription {
        id: i32,
    },

    CreateOrganizer {
        #[clap(long)]
        name: String,
        #[clap(long)]
        email: Option<String>,
        #[clap(long)]
        phone: Option<String>,
        #[clap(long)]
        tg_account: Option<String>,
    },
    FindOrganizer {
        id: i32,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    env::set_var("RUST_APP_LOG", "info");
    pretty_env_logger::init_custom_env("RUST_APP_LOG");
    let cli = Cli::parse();
    let mut db_url = std::env::var("DATABASE_URL").unwrap();

    if let Some(url) = cli.db_url {
        db_url = url;
    }

    let conn = get_sea_orm_connection(&db_url).await.unwrap();
    let logger = LogLogger::new(100).unwrap();

    match cli.command {
        Commands::CreateUser {
            last_name,
            first_name,
            email,
            phone,
            tg_account,
        } => {
            let new_user_request = UserCreationRequest {
                last_name,
                first_name,
                email,
                phone,
                tg_account,
            };
            let repo = SeaormUserRepository::new(conn.clone());
            let use_case = CreateUserUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let _id = use_case
                .execute(request_id, new_user_request)
                .await
                .unwrap();
        }
        Commands::FindUser { id } => {
            let user_id = UserID::<i32>::new(id);
            let repo = SeaormUserRepository::new(conn.clone());
            let use_case = FindUserUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let find_result = use_case
                .execute(
                    request_id,
                    (UserID::new(0), UserRole::System, UserID::new(id)),
                )
                .await
                .unwrap();
            if let Some(user) = find_result {
                info!("{}", user);
            } else {
                info!("User{} not found", id);
            }
        }
        Commands::RemoveUser { id } => {
            let user_id = UserID::<i32>::new(id);
            let repo = SeaormUserRepository::new(conn.clone());
            let use_case = RemoveUserUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let removal_result = use_case
                .execute(
                    request_id,
                    (UserID::new(0), UserRole::System, UserID::new(id)),
                )
                .await;
            match removal_result {
                Ok(id) => info!("User[{}] was removed successfully", id.inner()),
                Err(_e) => warn!("{}", _e),
            }
        }
        Commands::InnerUserEditRequest {
            id,
            role,
            last_name,
            first_name,
            email,
            phone,
            tg_account,
        } => {
            let repo = SeaormUserRepository::new(conn.clone());
            let edit_request = UserEditRequest {
                role,
                last_name,
                first_name,
                email,
                phone,
                tg_account,
            };
            let edit_use_case = EditUserUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let edit_result = edit_use_case
                .execute(
                    request_id,
                    (
                        UserID::new(0),
                        UserRole::System,
                        UserID::new(id),
                        edit_request,
                    ),
                )
                .await;
            if let Ok(id) = edit_result {
                info!("User[{}] role updated successfully", id.inner());
            } else {
                info!("Failed to update role for User[{}]", id);
            }
        }

        Commands::CreateOrganizer {
            name,
            email,
            phone,
            tg_account,
        } => {
            let new_organizer_request = OrganizerCreationRequest {
                name,
                email,
                phone,
                tg_account,
            };
            let repo = SeaormOrganizerRepository::new(conn.clone());
            let use_case = CreateOrganizerUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let id = use_case
                .execute(request_id, (new_organizer_request, SystemUser::new(), 0))
                .await
                .unwrap();
            info!("Organizer[{}] created successfully", id.inner());
        }
        Commands::FindOrganizer { id } => {
            let organizer_id = OrganizerID::<i32>::new(id);
            let repo = SeaormOrganizerRepository::new(conn.clone());
            let use_case = FindOrganizerUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let find_result = use_case.execute(request_id, organizer_id).await.unwrap();
            if let Some(organizer) = find_result {
                info!("Organizer[{}]: {}", id, organizer);
            } else {
                info!("Organizer[{}] not found", id);
            }
        }

        Commands::CreateLocation {
            address,
            latitude,
            longitude,
        } => {
            let new_location_request = LocationCreationRequest {
                address,
                latitude,
                longitude,
            };
            let repo = SeaormLocationRepository::new(conn.clone());
            let use_case = CreateLocationUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let id = use_case
                .execute(request_id, (new_location_request, SystemUser::new(), 0))
                .await
                .unwrap();
            info!("Location[{}] created successfully", id.inner());
        }
        Commands::FindLocation { id } => {
            let location_id = LocationID::<i32>::new(id);
            let repo = SeaormLocationRepository::new(conn.clone());
            let use_case = FindLocationUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let find_result = use_case.execute(request_id, location_id).await.unwrap();
            if let Some(location) = find_result {
                info!("Location[{}]{}", id, location);
            } else {
                info!("Location[{}] not found", id);
            }
        }

        Commands::AdAgentCreateEvent {
            title,
            description,
            user_id,
            location_id,
            organizer_id,
            category_ids,
            latitude,
            longitude,
            start_datetime,
            end_datetime,
            image_path,
        } => {
            let new_event_request = EventCreationRequest {
                title,
                description,
                user_id,
                location_id,
                organizer_id,
                category_ids,
                latitude,
                longitude,
                start_datetime,
                end_datetime,
                image_path,
            };
            let event_repo = SeaormEventRepository::new(conn.clone());
            let use_case = CreateEventUseCase::new(&event_repo, &logger);
            let request_id = Uuid::new_v4();
            let id = use_case
                .execute(request_id, (new_event_request, SystemUser::new(), 0))
                .await
                .unwrap();
            info!("Event[{}] created successfully", id.inner());
        }
        Commands::UserCreateEvent {
            title,
            description,
            user_id,
            location_id,
            organizer_id,
            category_ids,
            latitude,
            longitude,
            start_datetime,
            end_datetime,
            image_path,
        } => {
            let new_event_request = EventCreationRequest {
                title,
                description,
                user_id,
                location_id,
                organizer_id,
                category_ids,
                latitude,
                longitude,
                start_datetime,
                end_datetime,
                image_path,
            };
            let event_repo = SeaormEventRepository::new(conn.clone());
            let use_case = CreateEventUseCase::new(&event_repo, &logger);
            let request_id = Uuid::new_v4();
            let id = use_case
                .execute(request_id, (new_event_request, SystemUser::new(), 0))
                .await
                .unwrap();
            info!("Event[{}] created successfully", id.inner());
        }
        Commands::FindEvent { id } => {
            let event_id = EventID::<i32>::new(id);
            let repo = SeaormEventRepository::new(conn.clone());
            let use_case = FindEventUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let find_result = use_case.execute(request_id, event_id).await.unwrap();
            if let Some(event) = find_result {
                info!("Event[{}]: {}", id, event);
            } else {
                info!("Event[{}] not found", id);
            }
        }
        Commands::SearchEventsByCategories {
            target_latitude,
            target_longitude,
            max_distance_km,
            category_ids,
        } => {
            let event_repo = SeaormEventRepository::new(conn.clone());
            let use_case = SearchEventsUseCase::new(&event_repo, &logger);
            let category_filter = CategoryFilter {
                category_ids: category_ids
                    .iter()
                    .map(|id| (*id).into())
                    .collect::<HashSet<CategoryID<i32>>>(),
            };
            let coordinate_filter = CoordinateFilter {
                target_coordinates: Coordinates::new(
                    Latitude::new(target_latitude).unwrap(),
                    Longitude::new(target_longitude).unwrap(),
                ),
                distance_km: max_distance_km,
            };
            let filter = EventFilter {
                datetime_filter: None,
                coordinate_filter,
                category_filter: Some(category_filter),
                location_filter: None,
                amount_limit: None,
            };
            let request_id = Uuid::new_v4();
            let found_events = use_case.execute(request_id, (50.0, filter)).await.unwrap();
            if !found_events.is_empty() {
                for event in found_events.iter() {
                    info!("{}", event);
                }
            } else {
                info!("Events not found");
            }
        }
        Commands::RemoveEvent { id } => {
            let event_id = EventID::<i32>::new(id);
            let repo = SeaormEventRepository::new(conn.clone());
            let use_case = RemoveEventUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let removal_result = use_case.execute(request_id, event_id).await;
            match removal_result {
                Ok(id) => info!("Event[{}] was removed successfully", id.inner()),
                Err(_e) => warn!("{}", _e),
            }
        }
        Commands::lishEvent { id } => {
            let event_id = EventID::<i32>::new(id);
            let repo = SeaormEventRepository::new(conn.clone());
            let use_case = lishEventUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let lish_result = use_case.execute(request_id, event_id).await;
            match lish_result {
                Ok(id) => info!("Event[{}] was lished successfully", id.inner()),
                Err(_e) => warn!("{}", _e),
            }
        }
        Commands::WithdrawEvent { id } => {
            let event_id = EventID::<i32>::new(id);
            let repo = SeaormEventRepository::new(conn.clone());
            let use_case = WithdrawEventUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let withdraw_result = use_case.execute(request_id, event_id).await;
            match withdraw_result {
                Ok(id) => info!("Event[{}] was withdrawn successfully", id.inner()),
                Err(_e) => warn!("{}", _e),
            }
        }

        Commands::CreateSubscription {
            category,
            user_id,
            target_id,
        } => {
            let new_subscription_request = SubscriptionCreationRequest {
                category,
                user_id,
                target_id,
            };
            let event_repo = SeaormSubscriptionRepository::new(conn.clone());
            let use_case = CreateSubscriptionUseCase::new(&event_repo, &logger);
            let request_id = Uuid::new_v4();
            let id = use_case
                .execute(request_id, new_subscription_request)
                .await
                .unwrap();
            info!("Event[{}] created successfully", id.inner());
        }
        Commands::FindSubscription { id } => {
            let subscription_id = SubscriptionID::<i32>::new(id);
            let repo = SeaormSubscriptionRepository::new(conn.clone());
            let use_case = FindSubscriptionUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let find_result = use_case.execute(request_id, subscription_id).await.unwrap();
            if let Some(subscription) = find_result {
                info!("{}", subscription);
            } else {
                info!("Subscription[{}] not found", id);
            }
        }
        Commands::SearchSubscriptions { user_id } => {
            let repo = SeaormSubscriptionRepository::new(conn.clone());
            let use_case = SearchSubscriptionsUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let found_subscriptions = use_case.execute(request_id, user_id.into()).await.unwrap();
            if !found_subscriptions.is_empty() {
                for subscription in found_subscriptions.iter() {
                    info!("{}", subscription);
                }
            } else {
                info!("Subscriptions not found");
            }
        }
        Commands::RemoveSubscription { id } => {
            let subscription_id = SubscriptionID::<i32>::new(id);
            let repo = SeaormSubscriptionRepository::new(conn.clone());
            let use_case = RemoveSubscriptionUseCase::new(&repo, &logger);
            let request_id = Uuid::new_v4();
            let removal_result = use_case.execute(request_id, subscription_id).await;
            match removal_result {
                Ok(id) => info!("Subscription[{}] was removed successfully", id.inner()),
                Err(_e) => warn!("{}", _e),
            }
        }
    }

    Ok(())
}
