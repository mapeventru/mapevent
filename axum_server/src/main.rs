mod auth;
mod config;
mod connection;
mod jwt;
mod metrics;
mod routes;
mod tg_bot;

use axum::routing::delete;
use domain::errors::ApiError;
use domain::errors::StatusCode as DomainStatusCode;
use hyper::StatusCode;
use infrastructure::repositories::seaorm::seaorm_subscription_repository::SeaormSubscriptionRepository;
use routes::auth::*;
use routes::events::*;
use routes::locations::*;
use routes::organizers::*;
use routes::users::*;
use routes::users_subscriptions::*;

use auth::AuthService;
use config::AppConfig;
use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use infrastructure::repositories::seaorm::{
    seaorm_category_repository::SeaormCategoryRepository,
    seaorm_event_repository::SeaormEventRepository,
    seaorm_location_repository::SeaormLocationRepository,
};
use jwt::JWTService;
use routes::*;
use tg_bot::TelegramOTPService;

use arc_swap::ArcSwap;
use axum::{
    extract::Request,
    middleware::{self},
    response::IntoResponse,
    routing::patch,
    routing::{get, post},
    Router,
};
use log::warn;
use metrics::Sampler;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::debug;
use tracing_subscriber::{filter, layer::SubscriberExt, reload, util::SubscriberInitExt};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub sampler: Arc<Sampler>,
    pub config: Arc<ArcSwap<AppConfig>>,
    pub event_repository: Arc<RwLock<SeaormEventRepository>>,
    pub user_repository: Arc<RwLock<SeaormUserRepository>>,
    pub subscription_repository: Arc<RwLock<SeaormSubscriptionRepository>>,
    pub location_repository: Arc<RwLock<SeaormLocationRepository>>,
    pub organizer_repository: Arc<RwLock<SeaormOrganizerRepository>>,
    pub category_repository: Arc<RwLock<SeaormCategoryRepository>>,
    auth_service: Arc<AuthService>,
}

pub struct AppError(ApiError);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let api_error_code = self.0.get_error_code();
        let error_message = self.0.get_error_message();
        let (status, error_message) = match api_error_code {
            DomainStatusCode::ClientError => (StatusCode::BAD_REQUEST, error_message),
            DomainStatusCode::Unauthorized => (StatusCode::UNAUTHORIZED, error_message),
            DomainStatusCode::Forbidden => (StatusCode::FORBIDDEN, error_message),
            DomainStatusCode::NotFound => (StatusCode::NOT_FOUND, error_message),
            DomainStatusCode::InvalidRequestData => {
                (StatusCode::UNPROCESSABLE_ENTITY, error_message)
            }
            DomainStatusCode::ServerError => (StatusCode::INTERNAL_SERVER_ERROR, error_message),
        };
        (status, error_message).into_response()
    }
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let config_path_raw = std::env::var("CONFIG_PATH").unwrap();
    let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
    let tg_server = std::env::var("TG_SERVER").unwrap();
    let config_path = PathBuf::from_str(&config_path_raw).unwrap();
    let initial_config = Arc::new(config::load_config(&config_path).await.unwrap());
    let config = Arc::new(ArcSwap::from(initial_config));

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .with_level(true)
        .pretty();
    let filter = filter::EnvFilter::from_default_env()
        .add_directive("sqlx=warn".parse().unwrap())
        .add_directive("sea_orm=warn".parse().unwrap());
    let (filter, reload_handle) = reload::Layer::new(filter);
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(filter)
        .with(
            filter::EnvFilter::from_default_env()
                .add_directive("sqlx=warn".parse().unwrap())
                .add_directive("sea_orm=warn".parse().unwrap()),
        )
        .init();

    let db_url = std::env::var("DATABASE_URL").unwrap();
    debug!("connecting to db...");
    let conn = connection::get_sea_orm_connection(&db_url).await.unwrap();
    let event_repository = Arc::new(RwLock::new(SeaormEventRepository::new(conn.clone())));
    let user_repository = Arc::new(RwLock::new(SeaormUserRepository::new(conn.clone())));
    let subscription_repository =
        Arc::new(RwLock::new(SeaormSubscriptionRepository::new(conn.clone())));
    let location_repository = Arc::new(RwLock::new(SeaormLocationRepository::new(conn.clone())));
    let organizer_repository = Arc::new(RwLock::new(SeaormOrganizerRepository::new(conn.clone())));
    let category_repository = Arc::new(RwLock::new(SeaormCategoryRepository::new(conn.clone())));
    debug!("connected to db!");

    let sampler = Arc::new(Sampler::new(10));
    tokio::spawn(metrics::monitor_load(sampler.clone()));

    let telegram_service = TelegramOTPService::new(tg_bot_token, tg_server).await;
    let telegram_service_for_bot = telegram_service.clone();
    tokio::spawn(async move {
        telegram_service_for_bot.start_bot_listener().await;
    });

    let auth_service: AuthService = AuthService::new(JWTService::new().unwrap(), telegram_service);
    let state = AppState {
        sampler,
        config: config.clone(),
        event_repository,
        user_repository,
        subscription_repository,
        location_repository,
        organizer_repository,
        category_repository,
        auth_service: Arc::new(auth_service),
    };

    tokio::spawn(async move {
        if let Err(e) = config::watch_config(config.clone(), &reload_handle, config_path).await {
            warn!("Config watcher failed: {}", e);
        }
    });

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(|req: &Request| {
            let request_id = req.extensions().get::<Uuid>().unwrap();
            tracing::info_span!(
                "request",
                request_id = %request_id,
                method = %req.method(),
                uri = %req.uri(),
            )
        })
        .on_request(|request: &axum::http::Request<_>, _span: &tracing::Span| {
            let ip = request
                .headers()
                .get("x-forwarded-for")
                .and_then(|v| v.to_str().ok())
                .or_else(|| {
                    request
                        .headers()
                        .get("x-real-ip")
                        .and_then(|v| v.to_str().ok())
                })
                .unwrap_or("unknown");

            tracing::info!("Request from IP: {}", ip);
        })
        .on_response(
            |response: &axum::http::Response<_>,
             latency: std::time::Duration,
             _span: &tracing::Span| {
                tracing::info!(
                    "Response generated (status: {}) in {:?}",
                    response.status(),
                    latency
                );
            },
        )
        .on_failure(
            |error: tower_http::classify::ServerErrorsFailureClass,
             latency: std::time::Duration,
             _span: &tracing::Span| {
                match error {
                    tower_http::classify::ServerErrorsFailureClass::StatusCode(status) => {
                        tracing::error!("Server error: {}", status);
                    }
                    tower_http::classify::ServerErrorsFailureClass::Error(err) => {
                        tracing::error!("Handler error: {:?}", err);
                    }
                }
                tracing::error!("Failed after {:?}", latency);
            },
        );

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        // ###---AUTH---###
        .route("/api/v1/register", post(request_otp))
        .route("/api/v1/login", post(login))
        .route(
            "/api/v1/protected",
            get(protected_route).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // ###---USERS---###
        .route(
            "/api/v1/users/{user_id}",
            get(find_user).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/api/v1/users/{user_id}",
            delete(delete_user).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/api/v1/users/{user_id}",
            patch(edit_user).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // ###---USERS' SUBSCRIPTIONS---###
        .route(
            "/api/v1/users/{user_id}/subscriptions",
            post(create_subscription).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/api/v1/users/{user_id}/subscriptions",
            get(search_subscriptions).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // .route(
        //     "/api/v1/users/{user_id}/subscriptions/{sub_id}",
        //     get(find_subscription).layer(middleware::from_fn_with_state(
        //         state.clone(),
        //         auth_middleware,
        //     )),
        // )
        .route(
            "/api/v1/users/{user_id}/subscriptions/{sub_id}",
            delete(delete_subscription).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // ###---ORGANIZERS---###
        .route(
            "/api/v1/organizers",
            post(create_organizer).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route("/api/v1/organizers/search", post(search_organizers))
        .route(
            "/api/v1/organizers/{organizer_id}",
            get(find_organizer_by_id),
        )
        // ###---LOCATIONS---###
        .route(
            "/api/v1/locations",
            post(create_location).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route("/api/v1/locations/search", post(search_locations))
        .route("/api/v1/locations/{location_id}", get(find_location_by_id))
        // ###---EVENTS---###
        .route(
            "/api/v1/events",
            post(create_event).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route(
            "/api/v1/events/{event_id}",
            patch(edit_event).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route("/api/v1/events/{event_id}", get(find_event))
        .route(
            "/api/v1/events/{event_id}",
            delete(delete_event).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        .route("/api/v1/events/search", post(search_events))
        .route("/api/v1/events/{event_id}/image", get(serve_event_image))
        .route("/api/v1/events/categories", get(get_categories))
        // ###---SYSTEM + INDEX.HTML---###
        .layer(trace_layer)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            attach_request_id,
        ))
        .layer(cors)
        .fallback_service(
            ServeDir::new("/root/dist").not_found_service(ServeDir::new("/root/dist/index.html")),
        )
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
