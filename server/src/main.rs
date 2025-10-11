mod auth;
mod config;
mod connection;
mod jwt;
mod metrics;
mod routes;
mod tg_bot;

use config::AppConfig;
use domain::entities::event::Event;
use domain::entities::identifiers::CategoryID;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use infrastructure::repositories::seaorm::{
    seaorm_category_repository::SeaormCategoryRepository,
    seaorm_event_repository::SeaormEventRepository,
    seaorm_location_repository::SeaormLocationRepository,
};
use routes::*;

use arc_swap::ArcSwap;
use axum::{
    extract::Request,
    http::StatusCode,
    middleware::{self},
    response::IntoResponse,
    routing::patch,
    routing::{get, post},
    Router,
};
use log::warn;
use metrics::Sampler;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::debug;
use tracing_subscriber::{filter, layer::SubscriberExt, reload, util::SubscriberInitExt};
use uuid::Uuid;

use crate::auth::AuthService;
use crate::jwt::JWTService;
use crate::tg_bot::TelegramOTPService;

#[derive(Debug, Deserialize)]
pub struct GeoFilter {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_km: f64,
}

#[derive(Debug, Deserialize)]
pub struct CategoryFilter {
    pub categories: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct DateFilter {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Clone)]
pub struct AppState {
    pub sampler: Arc<Sampler>,
    pub config: Arc<ArcSwap<AppConfig>>,
    pub event_repository: Arc<RwLock<SeaormEventRepository>>,
    pub user_repository: Arc<RwLock<SeaormUserRepository>>,
    pub location_repository: Arc<RwLock<SeaormLocationRepository>>,
    pub category_repository: Arc<RwLock<SeaormCategoryRepository>>,
    auth_service: Arc<AuthService>,
}

#[derive(Debug, Serialize)]
pub struct EventsResponse {
    pub events: Vec<Event<i32>>,
}

#[derive(Debug, Serialize)]
pub struct CategoryItem {
    pub id: CategoryID<i32>,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CategoriesResponse {
    pub categories: Vec<CategoryItem>,
}

#[derive(Debug)]
pub enum AppError {
    NotFound,
    InternalServerError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            AppError::InternalServerError => {
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
        };
        (status, error_message).into_response()
    }
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let config_path_raw = std::env::var("CONFIG_PATH").unwrap();
    let tg_bot_token = std::env::var("TG_BOT_TOKEN").unwrap();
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
    let location_repository = Arc::new(RwLock::new(SeaormLocationRepository::new(conn.clone())));
    let category_repository = Arc::new(RwLock::new(SeaormCategoryRepository::new(conn.clone())));
    debug!("connected to db!");
    let sampler = Arc::new(Sampler::new(10));
    tokio::spawn(metrics::monitor_load(sampler.clone()));
    let telegram_service = TelegramOTPService::new(tg_bot_token);
    let telegram_service_for_bot = telegram_service.clone();
    telegram_service_for_bot.start_bot_listener().await;
    let auth_service: AuthService = AuthService::new(JWTService::new().unwrap(), telegram_service);
    let state = AppState {
        sampler,
        config: config.clone(),
        event_repository,
        user_repository,
        location_repository,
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
        .allow_origin(Any) // Allow all origins for local development
        .allow_methods(Any) // Allow all methods (GET, POST, OPTIONS, etc.)
        .allow_headers(Any); // Allow all headers

    let app = Router::new()
        .route("/api/request-otp", post(request_otp))
        .route("/api/login", post(login))
        .route(
            "/api/protected",
            get(protected_route).layer(middleware::from_fn(auth_middleware)),
        )
        .route("/api/events/create", post(create_event))
        .route("/api/events/edit", patch(edit_event))
        .route("/api/events/{event_id}/image", get(serve_event_image))
        .route("/api/events/categories", get(get_categories))
        .layer(trace_layer)
        .layer(middleware::from_fn(attach_request_id))
        .layer(cors)
        .fallback_service(
            ServeDir::new("/root/dist").not_found_service(ServeDir::new("/root/dist/index.html")),
        )
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
