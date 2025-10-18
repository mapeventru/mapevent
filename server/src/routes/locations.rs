use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::location::create_location_use_case::CreateLocationUseCase;
use application::use_cases::location::find_location_use_case::FindLocationUseCase;
use application::use_cases::location::search_locations_use_case::SearchLocationsUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use axum::extract::{Json, Path, State};
use axum::{extract::Query, Extension};
use domain::dto::requests::location::LocationCreationRequest;
use domain::entities::identifiers::{LocationID, UserID};
use domain::entities::location::Location;
use domain::entities::user::UserRole;
use infrastructure::logging::logger::LogLogger;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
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
        .execute(request_id, (UserRole::System, user_id))
        .await;
    let location_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            create_use_case
                .execute(request_id, (request, user, min_user_post_score))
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

    let find_use_case = FindLocationUseCase::new(location_repository, &logger);
    let location_option = find_use_case
        .execute(request_id, location_id)
        .await
        .map_err(|_e| AppError::InternalServerError)?;

    match location_option {
        Some(location) => Ok(Json(location)),
        None => Err(AppError::InternalServerError),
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
        .map_err(|_e| AppError::InternalServerError)?;

    match location_option {
        Some(location) => Ok(Json(location)),
        None => Err(AppError::NotFound),
    }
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
