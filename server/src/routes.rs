use crate::auth::{LoginRequest, LoginResponse, OTPRequest, OTPResponse};
use crate::{AppError, AppState, CategoriesResponse, CategoryItem, EventsResponse};
use application::use_cases::category::get_all_categories_use_case::GetAllCategoriesUseCase;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::event::edit_event_use_case::EditEventUseCase;
use application::use_cases::location::search_locations_use_case::SearchLocationsUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use application::use_cases::{
    event::search_events_use_case::SearchEventsUseCase, interfaces::AbstractUseCase,
};

use axum::body::Body;
use axum::response::Response;
use axum::{
    extract::{Json, Path, State},
    http::{header, StatusCode},
    response::IntoResponse,
};
use axum::{
    extract::{Query, Request},
    middleware::Next,
    Extension,
};
use domain::dto::requests::event::{EventCreationRequest, EventEditRequest};
use domain::entities::event::{Event, EventFilter};
use domain::entities::identifiers::EventID;
use domain::entities::location::Location;
use domain::repositories::location_repository;
use hyper::HeaderMap;
use infrastructure::logging::logger::LogLogger;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tokio::fs::File;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct LocationsParams {
    pub address: String,
    pub page_number: usize,
    pub page_size: usize,
}

#[derive(Debug, Serialize)]
pub struct LocationsResponse {
    pub locations: Vec<Location<i32>>,
}

pub async fn get_locations(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Query(params): Query<LocationsParams>,
) -> Result<Json<LocationsResponse>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let location_repository = &*state.location_repository.read().await;
    let search_use_case = SearchLocationsUseCase::new(location_repository, &logger);
    let max_page_size = state.config.load().max_page_size;
    let locations: Vec<Location<i32>> = search_use_case
        .execute(
            request_id,
            (
                params.address,
                params.page_number,
                params.page_size,
                max_page_size,
            ),
        )
        .await
        .map_err(|_e| AppError::InternalServerError)?;
    let response = LocationsResponse { locations };
    Ok(Json(response))
}

#[axum::debug_handler]
pub async fn search_events(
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
    let max_page_size = state.config.load().max_page_size;
    let events: Vec<Event<i32>> = search_use_case
        .execute(request_id, (max_radius, max_page_size, filter))
        .await
        .map_err(|_e| AppError::InternalServerError)?;
    let response = EventsResponse { events };
    Ok(Json(response))
}

#[axum::debug_handler]
pub async fn create_event(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(creation_request): Json<EventCreationRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let user_repository = &*state.user_repository.read().await;
    let find_user_by_id_use_case = FindUserUseCase::new(user_repository, &logger);
    let create_use_case = CreateEventUseCase::new(event_repository, &logger);

    let user_id = todo!(); // TODO
    let search_result = find_user_by_id_use_case.execute(request_id, user_id).await;
    let event_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            create_use_case
                .execute(request_id, (creation_request, user, min_user_post_score))
                .await
                .map_err(|_e| AppError::InternalServerError)?
        }
        Err(_e) => {
            return Err(AppError::InternalServerError);
        }
        _ => {
            return Err(AppError::NotFound);
        }
    };
    let response = event_id;
    Ok(Json(response))
}

// #[axum::debug_handler]
pub async fn edit_event(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(edit_request): Json<EventEditRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let user_repository = &*state.user_repository.read().await;
    let find_user_by_id_use_case = FindUserUseCase::new(user_repository, &logger);
    let edit_use_case = EditEventUseCase::new(event_repository, &logger);

    let user_id = todo!(); // TODO
    let search_result = find_user_by_id_use_case.execute(request_id, user_id).await;
    let event_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            edit_use_case
                .execute(request_id, edit_request)
                .await
                .map_err(|_e| AppError::InternalServerError)?
        }
        Err(_e) => {
            return Err(AppError::InternalServerError);
        }
        _ => {
            return Err(AppError::NotFound);
        }
    };
    let response = event_id;
    Ok(Json(response))
}

pub async fn serve_event_image(Path(image_name): Path<String>) -> Result<Response, AppError> {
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

// #[axum::debug_handler]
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

// #[axum::debug_middleware]
pub async fn attach_request_id(mut req: Request, next: Next) -> Response {
    let request_id = Uuid::new_v4();
    req.extensions_mut().insert(request_id);
    next.run(req).await
}

pub async fn request_otp(
    Extension(request_id): Extension<Uuid>,
    State(app_state): State<AppState>,
    Json(payload): Json<OTPRequest>,
) -> impl IntoResponse {
    let user_repo: std::sync::Arc<
        tokio::sync::RwLock<
            infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
        >,
    > = app_state.user_repository;
    let user_id = match payload.user_id {
        Some(id) => id,
        None => 0,
    };
    match app_state
        .auth_service
        .request_otp(&payload.username, user_id, user_repo, request_id)
        .await
    {
        Ok(response) => (StatusCode::OK, Json(response)),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(OTPResponse {
                success: false,
                message: format!("Internal server error: {}", e),
            }),
        ),
    }
}

pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    match app_state
        .auth_service
        .login(&payload.username, &payload.otp_code)
        .await
    {
        Ok(Some(login_response)) => (StatusCode::OK, Json(login_response)),
        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                token: "".to_string(),
                user_id: 0,
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(LoginResponse {
                token: "".to_string(),
                user_id: 0,
            }),
        ),
    }
}

pub async fn protected_route() -> impl IntoResponse {
    Json(json!({
        "message": "This is a protected route!",
        "status": "success"
    }))
}

#[axum::debug_middleware]
pub async fn auth_middleware(
    // State(app_state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = extract_token_from_headers(&headers).ok_or(StatusCode::UNAUTHORIZED)?;

    let app_state = request
        .extensions()
        .get::<AppState>()
        .expect("AppState missing from request extensions");

    match app_state.auth_service.verify_token(&token) {
        Ok(user_id) => {
            // You can add the user_id to the request extensions if needed
            request.extensions_mut().insert(user_id);
            let response = next.run(request).await;
            Ok(response)
        }
        Err(_) => Err(StatusCode::UNAUTHORIZED),
    }
}

fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get("authorization")?.to_str().ok()?;

    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
