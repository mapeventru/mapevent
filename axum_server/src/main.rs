#![deny(clippy::unwrap_used)]

mod routes;

use domain::errors::ApiError;
use domain::errors::StatusCode as DomainStatusCode;
use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
use infrastructure::repositories::seaorm::seaorm_subscription_repository::SeaormSubscriptionRepository;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use infrastructure::repositories::seaorm::{
    seaorm_category_repository::SeaormCategoryRepository,
    seaorm_event_repository::SeaormEventRepository,
    seaorm_location_repository::SeaormLocationRepository,
};
use routes::attach_request_id;
use routes::auth::*;
use routes::events::*;
use routes::locations::*;
use routes::organizers::*;
use routes::users::*;
use routes::users_subscriptions::*;
use server_common::auth::jwt::JWTService;
use server_common::auth::service::AuthService;
use server_common::auth::tg_bot::TelegramOTPService;
use server_common::utils::config;
use server_common::utils::connection;
use server_common::utils::metrics::{self, Sampler};

use arc_swap::ArcSwap;
use axum::{
    extract::Request,
    middleware::{self},
    response::IntoResponse,
    routing::{delete, get, patch, post},
    Router,
};
use hyper::StatusCode;
use log::warn;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::debug;
use tracing_subscriber::{filter, fmt, layer::SubscriberExt, reload, util::SubscriberInitExt};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub sampler: Arc<Sampler>,
    pub config: Arc<ArcSwap<config::AppConfig>>,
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
            DomainStatusCode::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, error_message),
            DomainStatusCode::ServerError => (StatusCode::INTERNAL_SERVER_ERROR, error_message),
        };
        (status, error_message).into_response()
    }
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let config_path_raw = std::env::var("CONFIG_PATH").expect("CONFIG_PATH should be set");
    let tg_bot_token = std::env::var("TG_BOT_TOKEN").expect("TG_BOT_TOKEN should be set");
    let tg_server = std::env::var("TG_SERVER").expect("TG_SERVER should be set");
    let is_read_only = std::env::var("READ_ONLY")
        .expect("READ_ONLY should be set")
        .to_lowercase()
        == "true";
    let port = std::env::var("PORT").expect("PORT should be set");
    let config_path = PathBuf::from_str(&config_path_raw).unwrap();
    let initial_config = Arc::new(
        config::load_config(&config_path)
            .await
            .expect("Can't load config"),
    );
    let config = Arc::new(ArcSwap::from(initial_config));

    let fmt_layer = fmt::layer()
        .json()
        .with_target(false)
        .with_level(true)
        .pretty();
    let filter = filter::EnvFilter::from_default_env()
        .add_directive(
            "sqlx=warn"
                .parse()
                .expect("Can't parse EnvFilter directive"),
        )
        .add_directive(
            "sea_orm=warn"
                .parse()
                .expect("Can't parse EnvFilter directive"),
        );
    let (filter, reload_handle) = reload::Layer::new(filter);
    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(filter)
        .with(
            filter::EnvFilter::from_default_env()
                .add_directive(
                    "sqlx=warn"
                        .parse()
                        .expect("Can't parse EnvFilter directive"),
                )
                .add_directive(
                    "sea_orm=warn"
                        .parse()
                        .expect("Can't parse EnvFilter directive"),
                ),
        )
        .init();

    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL should be set");
    debug!("connecting to db...");
    let conn = connection::get_sea_orm_connection(&db_url)
        .await
        .expect("Can't connect to database");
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

    let auth_service: AuthService = AuthService::new(
        JWTService::new().expect("Can't create JWTService"),
        telegram_service,
    );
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

    let trace_layer = TraceLayer::new_for_http().make_span_with(|req: &Request| {
        let request_id = req
            .extensions()
            .get::<Uuid>()
            .expect("Uuid should be set up in request extensions");
        tracing::info_span!(
            "request",
            request_id = %request_id,
            method = %req.method(),
            uri = %req.uri(),
        )
    });
    // .on_request(|request: &axum::http::Request<_>, _span: &tracing::Span| {
    //     let ip = request
    //         .headers()
    //         .get("x-forwarded-for")
    //         .and_then(|v| v.to_str().ok())
    //         .or_else(|| {
    //             request
    //                 .headers()
    //                 .get("x-real-ip")
    //                 .and_then(|v| v.to_str().ok())
    //         })
    //         .unwrap_or("unknown");
    //     tracing::info!("Request from IP: {}", ip);
    // })
    // .on_response(
    //     |response: &axum::http::Response<_>,
    //      latency: std::time::Duration,
    //      _span: &tracing::Span| {
    //         tracing::info!(
    //             "Response generated (status: {}) in {:?}",
    //             response.status(),
    //             latency
    //         );
    //     },
    // )
    // .on_failure(
    //     |error: tower_http::classify::ServerErrorsFailureClass,
    //      latency: std::time::Duration,
    //      _span: &tracing::Span| {
    //         match error {
    //             tower_http::classify::ServerErrorsFailureClass::StatusCode(status) => {
    //                 tracing::error!("Server error: {}", status);
    //             }
    //             tower_http::classify::ServerErrorsFailureClass::Error(err) => {
    //                 tracing::error!("Handler error: {:?}", err);
    //             }
    //         }
    //         tracing::error!("Failed after {:?}", latency);
    //     },
    // );

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let read_only_routes = Router::new()
        // ###---USERS---###
        .route(
            "/api/v1/users/{user_id}",
            get(find_user).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // ###---USERS' SUBSCRIPTIONS---###
        .route(
            "/api/v1/users/subscriptions/search",
            post(search_subscriptions).layer(middleware::from_fn_with_state(
                state.clone(),
                auth_middleware,
            )),
        )
        // ###---ORGANIZERS---###
        .route("/api/v1/organizers/search", post(search_organizers))
        .route(
            "/api/v1/organizers/{organizer_id}",
            get(find_organizer_by_id),
        )
        // ###---LOCATIONS---###
        .route("/api/v1/locations/search", post(search_locations))
        .route("/api/v1/locations/{location_id}", get(find_location_by_id))
        // ###---EVENTS---###
        .route("/api/v1/events/{event_id}", get(find_event))
        .route("/api/v1/events/search", post(search_events))
        .route("/api/v1/events/{event_id}/image", get(serve_event_image))
        .route("/api/v1/events/categories", get(get_categories));

    let app = match is_read_only {
        true => read_only_routes,
        false => read_only_routes
            // ###---AUTH---###
            .route("/api/v1/register", post(request_otp))
            .route("/api/v1/verify-otp", post(verify_otp))
            .route("/api/v1/verify-password", post(verify_password))
            // ###---USERS---###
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
            // ###---LOCATIONS---###
            .route(
                "/api/v1/locations",
                post(create_location).layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            )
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
            .route(
                "/api/v1/events/{event_id}",
                delete(delete_event).layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                )),
            ),
    }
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

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .expect("Can't setup TCP listener");
    debug!(
        "listening on {}",
        listener
            .local_addr()
            .expect("Should be able to retrieve local address")
    );
    axum::serve(listener, app)
        .await
        .expect("Can't start server");
}
