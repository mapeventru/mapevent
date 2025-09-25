use application::use_cases::category::get_all_categories_use_case::GetAllCategoriesUseCase;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::{
    event::search_events_use_case::SearchEventsUseCase, interfaces::AbstractUseCase,
};
use arc_swap::ArcSwap;
use axum::body::Body;
use axum::response::Response;
use axum::{
    extract::{Json, Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use domain::dto::requests::event::EventCreationRequest;
use domain::entities::event::{Event, EventFilter};
use domain::entities::identifiers::{CategoryID, EventID};
use infrastructure::{
    logging::logger::LogLogger,
    repositories::seaorm::{
        seaorm_category_repository::SeaormCategoryRepository,
        seaorm_event_repository::SeaormEventRepository,
        seaorm_location_repository::SeaormLocationRepository,
    },
};
use log::{info, warn};
use sea_orm::ConnectOptions;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;
use tokio::fs::File;
use tokio::sync::RwLock;
use tokio::time::sleep;
use tokio_util::io::ReaderStream;
use tower_http::{services::ServeDir, trace::TraceLayer};
use tracing::debug;
use tracing_subscriber::fmt::format::{Format, Pretty};
use tracing_subscriber::fmt::Layer;
use tracing_subscriber::layer::Layered;
use tracing_subscriber::{filter, layer::SubscriberExt, reload, util::SubscriberInitExt};
use uuid::Uuid;

mod metrics;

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

#[derive(Debug)]
pub struct Sampler {
    sample_rate: AtomicU32,
}

impl Sampler {
    fn new(rate: u32) -> Self {
        Sampler {
            sample_rate: AtomicU32::new(rate),
        }
    }

    fn set_rate(&self, new_rate: u32) {
        self.sample_rate.store(new_rate, Ordering::Relaxed);
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct AppConfig {
    pub max_search_radius: f64,
    pub log_level: String,
}

impl AppConfig {
    pub fn get_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.max_search_radius.to_bits().hash(&mut hasher);
        self.log_level.hash(&mut hasher);
        hasher.finish()
    }
}

async fn load_config(path: &PathBuf) -> anyhow::Result<AppConfig> {
    let config_str = fs::read_to_string(path).await?;
    Ok(serde_json::from_str(&config_str)?)
}

async fn watch_config(
    config: Arc<ArcSwap<AppConfig>>,
    handler: &LogHandle,
    path: PathBuf,
) -> anyhow::Result<()> {
    loop {
        match load_config(&path).await {
            Ok(new_config) => {
                let current_hash = config.load().get_hash();
                let new_hash = new_config.get_hash();

                if new_hash != current_hash {
                    config.store(Arc::new(new_config));
                    set_log_level(handler, config.load().log_level.to_owned()).await;
                    info!("Config reloaded");
                }
            }
            Err(e) => {
                warn!("Failed to reload config: {}", e);
            }
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
    }
}

async fn set_log_level(handler: &LogHandle, level: String) -> impl IntoResponse {
    let new_filter = match level.to_lowercase().as_str() {
        "error" => EnvFilter::new("error"),
        "warn" => EnvFilter::new("warn"),
        "info" => EnvFilter::new("info"),
        "debug" => EnvFilter::new("debug"),
        "trace" => EnvFilter::new("trace"),
        _ => return (StatusCode::BAD_REQUEST, "Invalid log level").into_response(),
    };

    if let Err(e) = handler.reload(new_filter) {
        tracing::error!("Failed to reload log level: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to change log level",
        )
            .into_response();
    }

    (StatusCode::OK, format!("Log level changed to {}", level)).into_response()
}

type LogHandle =
    reload::Handle<EnvFilter, Layered<Layer<Registry, Pretty, Format<Pretty>>, Registry>>;

#[derive(Clone)]
pub struct AppState {
    pub sampler: Arc<Sampler>,
    pub config: Arc<ArcSwap<AppConfig>>,
    pub event_repository: Arc<RwLock<SeaormEventRepository>>,
    pub location_repository: Arc<RwLock<SeaormLocationRepository>>,
    pub category_repository: Arc<RwLock<SeaormCategoryRepository>>,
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

#[axum::debug_handler]
async fn search_events(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(mut filter): Json<EventFilter<i32>>,
) -> Result<Json<EventsResponse>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let search_use_case = SearchEventsUseCase::new(event_repository, &logger);
    filter.location_filter = None;
    let max_radius = state.config.load().max_search_radius;
    let events: Vec<Event<i32>> = search_use_case
        .execute(request_id, (max_radius, filter))
        .await
        .map_err(|_e| AppError::InternalServerError)?;
    let response = EventsResponse { events };
    Ok(Json(response))
}

#[axum::debug_handler]
async fn create_event(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(creation_request): Json<EventCreationRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let create_use_case = CreateEventUseCase::new(event_repository, &logger);
    let event_id = create_use_case
        .execute(request_id, creation_request)
        .await
        .map_err(|_e| AppError::InternalServerError)?;
    let response = event_id;
    Ok(Json(response))
}

async fn serve_event_image(Path(image_name): Path<String>) -> Result<Response, AppError> {
    if image_name.contains("..") || image_name.contains('/') {
        return Err(AppError::NotFound);
    }

    let path = PathBuf::from("./event_images").join(image_name);
    let file = File::open(&path).await.map_err(|_| AppError::NotFound)?;

    let stream = ReaderStream::new(file);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from_stream(stream))
        .unwrap();

    Ok(response)
}

#[axum::debug_handler]
pub async fn get_categories(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<CategoriesResponse>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let category_repository = &*state.category_repository.read().await;
    let use_case = GetAllCategoriesUseCase::new(category_repository, &logger);
    let categories = use_case
        .execute(request_id, ())
        .await
        .map_err(|_e| AppError::InternalServerError)?
        .inner
        .into_iter()
        .map(|i| CategoryItem { id: i.0, name: i.1 })
        .collect();
    let response = CategoriesResponse { categories };
    Ok(Json(response))
}

use axum::{extract::Request, middleware, middleware::Next, Extension};

async fn attach_request_id(mut req: Request, next: Next) -> Response {
    let request_id = Uuid::new_v4();
    req.extensions_mut().insert(request_id);
    next.run(req).await
}

async fn monitor_load(sampler: Arc<Sampler>) {
    use sysinfo::System;
    let mut sys = System::new();

    loop {
        let metrics = metrics::collect_metrics(&mut sys).await;
        let new_rate = metrics::calculate_sample_rate(&sys, &metrics);
        if new_rate < 100 {
            info!("sample_rate: {}", new_rate);
        }
        sampler.set_rate(new_rate);
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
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
            .sqlx_logging(false);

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

use tracing_subscriber::{EnvFilter, Registry};

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    let config_path_raw = std::env::var("CONFIG_PATH").unwrap();
    let config_path = PathBuf::from_str(&config_path_raw).unwrap();
    let initial_config = Arc::new(load_config(&config_path).await.unwrap());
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
    let conn = get_sea_orm_connection(&db_url).await.unwrap();
    let event_repository = Arc::new(RwLock::new(SeaormEventRepository::new(conn.clone())));
    let location_repository = Arc::new(RwLock::new(SeaormLocationRepository::new(conn.clone())));
    let category_repository = Arc::new(RwLock::new(SeaormCategoryRepository::new(conn.clone())));
    debug!("connected to db!");
    let sampler = Arc::new(Sampler::new(10));
    tokio::spawn(monitor_load(sampler.clone()));
    let state = AppState {
        sampler,
        config: config.clone(),
        event_repository,
        location_repository,
        category_repository,
    };
    tokio::spawn(async move {
        if let Err(e) = watch_config(config.clone(), &reload_handle, config_path).await {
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
    let app = Router::new()
        .route("/api/events/search", post(search_events))
        .route("/api/events/create", post(create_event))
        .route("/api/events/{event_id}/image", get(serve_event_image))
        .route("/api/events/categories", get(get_categories))
        .layer(trace_layer)
        .layer(middleware::from_fn(attach_request_id))
        .fallback_service(
            ServeDir::new("/root/dist").not_found_service(ServeDir::new("/root/dist/index.html")),
        )
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
