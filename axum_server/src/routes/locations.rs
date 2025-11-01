use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::location::create_location_use_case::CreateLocationUseCase;
use application::use_cases::location::find_location_use_case::FindLocationUseCase;
use application::use_cases::location::get_locations_last_page_use_case::GetLocationsLastPageUseCase;
use application::use_cases::location::search_locations_use_case::{
    LocationSearchRequest, LocationSearchResponse, SearchLocationsUseCase,
};
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use axum::extract::{Json, Path, State};
use axum::Extension;
use domain::dto::requests::location::LocationCreationRequest;
use domain::entities::identifiers::{LocationID, UserID};
use domain::entities::location::Location;
use domain::entities::pagination::PaginationResponse;
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
use infrastructure::logging::logger::LogLogger;
use std::sync::atomic::Ordering;
use uuid::Uuid;

pub async fn create_location(
    Extension(request_id): Extension<Uuid>,
    Extension(user_id): Extension<UserID<i32>>,
    State(state): State<AppState>,
    Json(request): Json<LocationCreationRequest>,
) -> Result<Json<Location<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let location_repository = &*state.location_repository.read().await;
    let create_use_case = CreateLocationUseCase::new(location_repository, &logger);
    let user_repository = &*state.user_repository.read().await;
    let find_user_by_id_use_case = FindUserUseCase::new(user_repository, &logger);
    let search_result = find_user_by_id_use_case
        .execute(request_id, (user_id.clone(), UserRole::System, user_id))
        .await;
    let location_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            create_use_case
                .execute(request_id, (request, user, min_user_post_score))
                .await
                .map_err(|e| AppError(e))?
        }
        Ok(_) => {
            let err = ErrorHandlingUtils::not_found_error("user-creator not found", None);
            return Err(AppError(err));
        }
        Err(e) => {
            return Err(AppError(e));
        }
    };

    let find_use_case = FindLocationUseCase::new(location_repository, &logger);
    let location_option = find_use_case
        .execute(request_id, location_id)
        .await
        .map_err(|e| AppError(e))?;

    match location_option {
        Some(location) => Ok(Json(location)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("location not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn find_location_by_id(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Path(raw_location_id): Path<i32>,
) -> Result<Json<Location<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let location_repository = &*state.location_repository.read().await;
    let location_id = LocationID::<i32>::new(raw_location_id);
    let find_use_case = FindLocationUseCase::new(location_repository, &logger);
    let location_option = find_use_case
        .execute(request_id, location_id)
        .await
        .map_err(|e| AppError(e))?;

    match location_option {
        Some(location) => Ok(Json(location)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("location not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn search_locations(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(search_request): Json<LocationSearchRequest>,
) -> Result<Json<LocationSearchResponse<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let location_repository = &*state.location_repository.read().await;
    let get_last_page_use_case = GetLocationsLastPageUseCase::new(location_repository, &logger);
    let search_use_case = SearchLocationsUseCase::new(location_repository, &logger);
    let current_page = search_request.pagination.current_page;
    let max_page_size = state.config.load().max_page_size;
    let last_page = get_last_page_use_case
        .execute(
            request_id,
            (search_request.pagination.page_size, max_page_size),
        )
        .await
        .map_err(|e| AppError(e))?;
    let locations = search_use_case
        .execute(request_id, (search_request, max_page_size))
        .await
        .map_err(|e| AppError(e))?;

    let pagination = PaginationResponse {
        // page_size: search_results.page_size,
        current_page,
        last_page,
    };
    let response = LocationSearchResponse {
        locations,
        pagination,
    };
    Ok(Json(response))
}
