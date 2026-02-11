use crate::routes::{CategoriesResponse, CategoryItem};
use crate::{AppError, AppState};
use application::use_cases::category::get_all_categories_use_case::GetAllCategoriesUseCase;
use application::use_cases::event::create_event_use_case::CreateEventUseCase;
use application::use_cases::event::edit_event_use_case::EditEventUseCase;
use application::use_cases::event::find_event_use_case::FindEventUseCase;
// use application::use_cases::event::get_events_last_page_use_case::GetEventsLastPageUseCase;
use application::use_cases::event::remove_event_use_case::RemoveEventUseCase;
use application::use_cases::event::search_events_use_case::{
    SearchEventsResults, SearchEventsUseCase,
};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use domain::dto::requests::event::{EventCreationRequest, EventEditRequest};
use domain::entities::event::{Event, EventFilter};
use domain::entities::identifiers::{EventID, UserID};
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
use infrastructure::logging::logger::LogLogger;

use axum::body::Body;
use axum::response::Response;
use axum::Extension;
use axum::{
    extract::{Json, Path, State},
    http::header,
};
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
    Json(filter): Json<EventFilter<i32>>,
) -> Result<Json<SearchEventsResults<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    // let get_last_page_use_case = GetEventsLastPageUseCase::new(event_repository, &logger);
    let search_use_case = SearchEventsUseCase::new(event_repository, &logger);
    // let current_page = filter.pagination.current_page;
    let max_radius = state.config.load().max_search_radius;
    let max_page_size = state.config.load().max_page_size;

    // let last_page = get_last_page_use_case
    //     .execute(request_id, (filter.pagination.page_size, max_page_size))
    //     .await
    //     .map_err(AppError)?;

    let results = search_use_case
        .execute(request_id, (filter, max_radius, max_page_size))
        .await
        .map_err(AppError)?;

    // let pagination = PaginationResponse {
    //     // page_size: search_results.page_size,
    //     current_page,
    //     last_page,
    // };
    // let response = EventsResponse { events, pagination };
    Ok(Json(results))
}

#[axum::debug_handler]
pub async fn create_event(
    Extension(request_id): Extension<Uuid>,
    Extension(user_id): Extension<UserID<i32>>,
    State(state): State<AppState>,
    Json(creation_request): Json<EventCreationRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let user_repository = &*state.user_repository.read().await;
    let find_user_by_id_use_case = FindUserUseCase::new(user_repository, &logger);
    let create_use_case = CreateEventUseCase::new(event_repository, &logger);
    let search_result = find_user_by_id_use_case
        .execute(request_id, (user_id.clone(), UserRole::System, user_id))
        .await;
    let event_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            create_use_case
                .execute(request_id, (creation_request, user, min_user_post_score))
                .await
                .map_err(AppError)?
        }
        Ok(_) => {
            let err = ErrorHandlingUtils::not_found_error("user-creator not found", None);
            return Err(AppError(err));
        }
        Err(e) => {
            return Err(AppError(e));
        }
    };
    let response = event_id;
    Ok(Json(response))
}

// #[axum::debug_handler]
pub async fn edit_event(
    Extension(request_id): Extension<Uuid>,
    Extension(user_id): Extension<UserID<i32>>,
    Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
    Json(edit_request): Json<EventEditRequest>,
) -> Result<Json<EventID<i32>>, AppError> {
    let event_id = EventID::from_str(&event_id).map_err(AppError)?;
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let edit_use_case = EditEventUseCase::new(event_repository, &logger);
    let edit_result = edit_use_case
        .execute(request_id, (user_role, user_id, event_id, edit_request))
        .await;
    let event_id = match edit_result {
        Ok(event_id) => event_id,
        Err(e) => {
            return Err(AppError(e));
        }
    };
    let response = event_id;
    Ok(Json(response))
}

pub async fn serve_event_image(Path(image_name): Path<String>) -> Result<Response, AppError> {
    if image_name.contains("..") || image_name.contains('/') {
        let err = ErrorHandlingUtils::not_found_error("image not found", None);
        return Err(AppError(err));
    }

    let path = PathBuf::from("./event_images").join(image_name);
    let file = File::open(&path).await.map_err(|_| {
        let err = ErrorHandlingUtils::not_found_error("images folder not found", None);
        AppError(err)
    })?;

    let stream = ReaderStream::new(file);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "image/jpeg")
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from_stream(stream))
        .map_err(|_| {
            AppError(ErrorHandlingUtils::application_error(
                "serve_event_image error",
                None,
            ))
        })?;

    Ok(response)
}

// #[axum::debug_handler]
pub async fn get_categories(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<CategoriesResponse>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let category_repository = &*state.category_repository.read().await;
    let use_case = GetAllCategoriesUseCase::new(category_repository, &logger);
    let categories = use_case
        .execute(request_id, ())
        .await
        .map_err(AppError)?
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
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let find_use_case = FindEventUseCase::new(event_repository, &logger);

    let event_id = EventID::from_str(&event_id).map_err(AppError)?;

    let event_option = find_use_case
        .execute(request_id, event_id)
        .await
        .map_err(AppError)?;

    match event_option {
        Some(event) => Ok(Json(event)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("event not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn delete_event(
    Extension(request_id): Extension<Uuid>,
    Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(event_id): Path<String>,
) -> Result<Json<EventID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let remove_use_case = RemoveEventUseCase::new(event_repository, &logger);

    let event_id = EventID::from_str(&event_id).map_err(AppError)?;

    println!("user_role: {:?}", user_role);
    let event_id = remove_use_case
        .execute(request_id, (user_role, event_id))
        .await
        .map_err(AppError)?;

    let response = event_id;
    Ok(Json(response))
}
