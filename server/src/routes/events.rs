use crate::{AppError, AppState, CategoriesResponse, CategoryItem, EventsResponse};
use application::use_cases::category::get_all_categories_use_case::GetAllCategoriesUseCase;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::event::edit_event_use_case::EditEventUseCase;
use application::use_cases::event::find_event_use_case::FindEventUseCase;
use application::use_cases::event::remove_event_use_case::RemoveEventUseCase;
use application::use_cases::event::search_events_use_case::SearchEventsUseCase;
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use axum::body::Body;
use axum::response::Response;
use axum::Extension;
use axum::{
    extract::{Json, Path, State},
    http::header,
};
use domain::dto::requests::event::{EventCreationRequest, EventEditRequest};
use domain::entities::event::{Event, EventFilter};
use domain::entities::identifiers::EventID;
use infrastructure::logging::logger::LogLogger;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use tokio::fs::File;
use tokio_util::io::ReaderStream;
use uuid::Uuid;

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
    Path(event_id): Path<String>,
    Json(edit_request): Json<EventEditRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let event_id = EventID::from_str(&event_id).map_err(|_e| {
        // let err_msg = format!("'{}'", e.message);
        // ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        AppError::UnprocessableContent
    })?;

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
                .execute(request_id, (event_id, edit_request))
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

pub async fn find_event(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
) -> Result<Json<Event<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let find_use_case = FindEventUseCase::new(event_repository, &logger);

    let event_id = EventID::from_str(&event_id).map_err(|_e| AppError::UnprocessableContent)?;

    let event_option = find_use_case
        .execute(request_id, event_id)
        .await
        .map_err(|_e| AppError::InternalServerError)?;

    match event_option {
        Some(event) => Ok(Json(event)),
        None => Err(AppError::NotFound),
    }
}
pub async fn delete_event(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let event_repository = &*state.event_repository.read().await;
    let remove_use_case = RemoveEventUseCase::new(event_repository, &logger);

    let event_id = EventID::from_str(&event_id).map_err(|_e| {
        // let err_msg = format!("'{}'", e.message);
        // ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        AppError::UnprocessableContent
    })?;

    let event_id = remove_use_case
        .execute(request_id, event_id)
        .await
        .map_err(|_e| AppError::InternalServerError)?;

    let response = event_id;
    Ok(Json(response))
}
