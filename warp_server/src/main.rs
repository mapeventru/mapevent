mod routes;

use domain::entities::identifiers::CategoryID;
use domain::errors::ApiError;
use routes::auth::*;
use routes::events::*;
use server_common::auth::jwt::JWTService;
use server_common::auth::service::AuthService;
use server_common::auth::tg_bot::TelegramOTPService;
use server_common::utils::config;
use server_common::utils::connection;
use server_common::utils::metrics::{self, Sampler};
// use tower::ServiceBuilder;
// use tower_http::trace::TraceLayer;
use arc_swap::ArcSwap;
use infrastructure::repositories::seaorm::seaorm_organizer_repository::SeaormOrganizerRepository;
use infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository;
use infrastructure::repositories::seaorm::{
    seaorm_category_repository::SeaormCategoryRepository,
    seaorm_event_repository::SeaormEventRepository,
    seaorm_location_repository::SeaormLocationRepository,
};
use log::warn;
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::debug;
use tracing_subscriber::{filter, layer::SubscriberExt, reload, util::SubscriberInitExt};
use uuid::Uuid;
use warp::{
    self,
    filters::cors::cors, //, trace::Trace},
    http::Method,
    http::StatusCode as WarpStatusCode,
    Filter,
    Rejection,
    Reply,
};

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
    pub config: Arc<ArcSwap<config::AppConfig>>,
    pub event_repository: Arc<RwLock<SeaormEventRepository>>,
    pub user_repository: Arc<RwLock<SeaormUserRepository>>,
    pub location_repository: Arc<RwLock<SeaormLocationRepository>>,
    pub organizer_repository: Arc<RwLock<SeaormOrganizerRepository>>,
    pub category_repository: Arc<RwLock<SeaormCategoryRepository>>,
    auth_service: Arc<AuthService>,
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
pub struct AppError(ApiError);

impl warp::reject::Reject for AppError {}

// impl Into<warp::reject::Rejection> for AppError {
//     fn into(self) -> Rejection {
//         warp::reject::custom(self)
//     }
// }

// impl AppError {
//     fn into_reply(self) -> impl Reply {
//         let api_error_code = self.0.get_error_code();
//         let error_message = self.0.get_error_message();
//         let status = match api_error_code {
//             DomainStatusCode::ClientError => WarpStatusCode::BAD_REQUEST,
//             DomainStatusCode::Unauthorized => WarpStatusCode::UNAUTHORIZED,
//             DomainStatusCode::Forbidden => WarpStatusCode::FORBIDDEN,
//             DomainStatusCode::NotFound => WarpStatusCode::NOT_FOUND,
//             DomainStatusCode::InvalidRequestData => WarpStatusCode::UNPROCESSABLE_ENTITY,
//             DomainStatusCode::ServerError => WarpStatusCode::INTERNAL_SERVER_ERROR,
//         };
//         warp::reply::with_status(error_message, status)
//     }
// }

#[derive(Serialize)]
struct ErrorMessage {
    code: u16,
    message: String,
}

// async fn handle_rejection(err: Rejection) -> Result<impl Reply, Infallible> {
//     let code;
//     let message;

//     if err.is_not_found() {
//         code = WarpStatusCode::NOT_FOUND;
//         message = "NOT_FOUND";
//     } else if let Some(_) = err.find::<warp::reject::MethodNotAllowed>() {
//         // We can handle a specific error, here METHOD_NOT_ALLOWED,
//         // and render it however we want
//         code = WarpStatusCode::METHOD_NOT_ALLOWED;
//         message = "METHOD_NOT_ALLOWED";
//     } else {
//         // We should have expected this... Just log and say its a 500
//         eprintln!("unhandled rejection: {:?}", err);
//         code = WarpStatusCode::INTERNAL_SERVER_ERROR;
//         message = "UNHANDLED_REJECTION";
//     }

//     let json = warp::reply::json(&ErrorMessage {
//         code: code.as_u16(),
//         message: message.into(),
//     });

//     Ok(warp::reply::with_status(json, code))
// }

async fn handle_rejection(err: Rejection) -> Result<impl Reply, Infallible> {
    // println!("err: {:#?}", &err);

    let status_code;
    let message;

    if let Some(app_error) = err.find::<AppError>() {
        status_code = WarpStatusCode::from_u16(app_error.0.code as u16).unwrap();
        message = warp::reply::json(&ErrorMessage {
            code: status_code.as_u16(),
            message: app_error.0.get_error_message(),
        });
    } else if err.find::<AuthError>().is_some() {
        status_code = WarpStatusCode::UNAUTHORIZED;
        message = warp::reply::json(&ErrorMessage {
            code: status_code.as_u16(),
            message: "Invalid or missing authentication token".to_owned(),
        });
    } else if err.is_not_found() {
        status_code = WarpStatusCode::NOT_FOUND;
        message = warp::reply::json(&ErrorMessage {
            code: status_code.as_u16(),
            message: "The requested resource was not found".to_string(),
        });
    } else {
        status_code = WarpStatusCode::INTERNAL_SERVER_ERROR;
        message = warp::reply::json(&ErrorMessage {
            code: status_code.as_u16(),
            message: "Internal server error".to_string(),
        });
    }

    return Ok(warp::reply::with_status(message, status_code));
}

pub fn attach_request_id() -> impl warp::Filter<Extract = (Uuid,), Error = Infallible> + Clone {
    warp::any().map(|| Uuid::new_v4())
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

    let cors = cors()
        .allow_origin("http://localhost")
        .allow_methods(&[
            Method::POST,
            Method::GET,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers([
            "User-Agent",
            "Sec-Fetch-Mode",
            "Referer",
            "Origin",
            "Access-Control-Request-Method",
            "Access-Control-Request-Headers",
            "Host",
            "Connection",
            "Accept",
            "Origin",
            "Sec-Fetch-Mode",
            "Sec-Fetch-Site",
            "Sec-Fetch-Dest",
            "Accept-Encoding",
            "Accept-Language",
            "Content-Type",
            "Authorization",
        ])
        .allow_credentials(true);

    let trace = warp::trace(|info| {
        tracing::info_span!(
            "request",
            method = %info.method(),
            path = %info.path(),
            headers = ?info.request_headers(),
            version = ?info.version(),
        )
    });

    let state_filter = {
        let state = state.clone();
        warp::any().map(move || state.clone())
    };

    // ###---AUTH---###
    let register_route = warp::path!("api" / "v1" / "register")
        .and(warp::post())
        .and(attach_request_id())
        .and(state_filter.clone())
        .and(warp::body::json())
        .and(warp::query::<RequestOTPQueryParams>())
        .and_then(request_otp);

    let login_route = warp::path!("api" / "v1" / "login")
        .and(warp::post())
        .and(state_filter.clone())
        .and(warp::body::json())
        .and(warp::query::<RequestOTPQueryParams>())
        .and_then(login);

    // // For routes that require authentication, use the auth middleware:
    // let authenticated_user_routes = warp::path!("api" / "v1" / "users" / u32)
    //     .and(warp::get())
    //     .and(attach_request_id()) // request_id
    //     .and(auth_middleware(state.clone())) // user_id and user_role
    //     .and(state_filter.clone()) // state
    //     .and_then(find_user);

    // // ###---USERS---###
    // let find_user_route = warp::path!("api" / "v1" / "users" / u32)
    //     .and(warp::get())
    //     .and(state_filter.clone())
    //     .and_then(find_user);

    // let delete_user_route = warp::path!("api" / "v1" / "users" / u32)
    //     .and(warp::delete())
    //     .and(state_filter.clone())
    //     .and_then(delete_user);

    // let edit_user_route = warp::path!("api" / "v1" / "users" / u32)
    //     .and(warp::patch())
    //     .and(state_filter.clone())
    //     .and_then(edit_user);

    // // ###---ORGANIZERS---###
    // let create_organizer_route = warp::path!("api" / "v1" / "organizers")
    //     .and(warp::post())
    //     .and(state_filter.clone())
    //     .and_then(create_organizer);

    // let get_organizers_route = warp::path!("api" / "v1" / "organizers")
    //     .and(warp::get())
    //     .and(state_filter.clone())
    //     .and_then(get_organizers);

    // let find_organizer_route = warp::path!("api" / "v1" / "organizers" / u32)
    //     .and(warp::get())
    //     .and(state_filter.clone())
    //     .and_then(find_organizer_by_id);

    // // ###---LOCATIONS---###
    // let create_location_route = warp::path!("api" / "v1" / "locations")
    //     .and(warp::post())
    //     .and(state_filter.clone())
    //     .and_then(create_location);

    // let get_locations_route = warp::path!("api" / "v1" / "locations")
    //     .and(warp::get())
    //     .and(state_filter.clone())
    //     .and_then(get_locations);

    // let find_location_route = warp::path!("api" / "v1" / "locations" / u32)
    //     .and(warp::get())
    //     .and(state_filter.clone())
    //     .and_then(find_location_by_id);

    // ###---EVENTS---###
    // // Example route with all the filters
    // let search_events_route = warp::path!("api" / "v1" / "events" / "search")
    //     .and(warp::post())
    //     .and(attach_request_id())
    //     .and(state_filter.clone()) // Adds state parameter
    //     .and(warp::body::json()) // Adds filter parameter
    //     .and_then(search_events);

    let create_event_route = warp::path!("api" / "v1" / "events")
        .and(warp::post())
        .and(attach_request_id()) // request_id
        .and(auth_middleware(state.clone())) // user_id and user_role
        .and(state_filter.clone()) // state
        .and(warp::body::json()) // creation_request
        .and_then(create_event);

    let find_event_route = warp::path!("api" / "v1" / "events" / i32)
        .and(warp::get())
        .and(attach_request_id()) // request_id
        .and(state_filter.clone()) // state
        .and_then(find_event);

    let edit_event_route = warp::path!("api" / "v1" / "events" / i32)
        .and(warp::patch())
        .and(attach_request_id())
        .and(auth_middleware(state.clone()))
        .and(state_filter.clone()) // state
        .and(warp::body::json())
        .and_then(edit_event);

    let delete_event_route = warp::path!("api" / "v1" / "events" / i32)
        .and(warp::delete())
        .and(attach_request_id())
        .and(auth_middleware(state.clone()))
        .and(state_filter.clone())
        .and_then(delete_event);

    let search_events_route = warp::path!("api" / "v1" / "events" / "search")
        .and(warp::post())
        .and(attach_request_id())
        .and(state_filter.clone())
        .and(warp::body::json())
        .and_then(search_events);

    let serve_event_image_route = warp::path!("api" / "v1" / "events" / String / "image")
        .and(warp::get())
        // .and(attach_request_id())
        // .and(state_filter.clone())
        .and_then(serve_event_image);

    let get_categories_route = warp::path!("api" / "v1" / "events" / "categories")
        .and(warp::get())
        .and(attach_request_id())
        .and(state_filter.clone())
        .and_then(get_categories);

    let api_routes = register_route
        .or(login_route)
        // .or(find_user_route)
        // .or(delete_user_route)
        // .or(edit_user_route)
        // .or(create_organizer_route)
        // .or(get_organizers_route)
        // .or(find_organizer_route)
        // .or(create_location_route)
        // .or(get_locations_route)
        // .or(find_location_route)
        .or(create_event_route)
        .or(edit_event_route)
        .or(find_event_route)
        .or(delete_event_route)
        .or(search_events_route)
        .or(serve_event_image_route)
        .or(get_categories_route);

    // .fallback_service(
    //     ServeDir::new("/root/dist").not_found_service(ServeDir::new("/root/dist/index.html")),
    // )

    let static_files = warp::fs::dir("/root/dist");

    let fallback = warp::fs::file("/root/dist/index.html");

    // let trace_layer = TraceLayer::new_for_http()
    //     .make_span_with(|req: &hyper::Request<_>| {
    //         let request_id = req
    //             .extensions()
    //             .get::<Uuid>()
    //             .map(|id| id.to_string())
    //             .unwrap_or_else(|| "unknown".to_string());
            
    //         // let request_id = req.extensions().get::<Uuid>().unwrap();
    //         tracing::info_span!(
    //             "request",
    //             request_id = %request_id,
    //             method = %req.method(),
    //             uri = %req.uri(),
    //         )
    //     })
    //     .on_request(|request: &hyper::Request<_>, _span: &tracing::Span| {
    //         let ip = request
    //             .headers()
    //             .get("x-forwarded-for")
    //             .and_then(|v| v.to_str().ok())
    //             .or_else(|| {
    //                 request
    //                     .headers()
    //                     .get("x-real-ip")
    //                     .and_then(|v| v.to_str().ok())
    //             })
    //             .unwrap_or("unknown");
    //         tracing::info!("Request from IP: {}", ip);
    //     })
    //     .on_response(
    //         |response: &hyper::http::Response<_>,
    //          latency: std::time::Duration,
    //          _span: &tracing::Span| {
    //             tracing::info!(
    //                 "Response generated (status: {}) in {:?}",
    //                 response.status(),
    //                 latency
    //             );
    //         },
    //     )
    //     .on_failure(
    //         |error: tower_http::classify::ServerErrorsFailureClass,
    //          latency: std::time::Duration,
    //          _span: &tracing::Span| {
    //             match error {
    //                 tower_http::classify::ServerErrorsFailureClass::StatusCode(status) => {
    //                     tracing::error!("Server error: {}", status);
    //                 }
    //                 tower_http::classify::ServerErrorsFailureClass::Error(err) => {
    //                     tracing::error!("Handler error: {:?}", err);
    //                 }
    //             }
    //             tracing::error!("Failed after {:?}", latency);
    //         },
    //     );

    // let service = ServiceBuilder::new()
    //     .layer(trace_layer);

    let app = api_routes
        .or(static_files)
        .or(fallback)
        .with(cors)
        .with(trace)
        .recover(handle_rejection);

    debug!("listening on 0.0.0.0:3000");
    warp::serve(app).run(([0, 0, 0, 0], 3000)).await;
}
