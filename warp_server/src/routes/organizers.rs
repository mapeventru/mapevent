use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::organizer::create_organizer_use_case::CreateOrganizerUseCase;
use application::use_cases::organizer::find_organizer_use_case::FindOrganizerUseCase;
use application::use_cases::organizer::search_organizers_use_case::SearchOrganizersUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use axum::extract::{Json, Path, State};
use axum::{extract::Query, Extension};
use domain::dto::requests::organizer::OrganizerCreationRequest;
use domain::entities::identifiers::{OrganizerID, UserID};
use domain::entities::organizer::Organizer;
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
use infrastructure::logging::logger::LogLogger;
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct OrganizersParams {
    pub name: String,
    pub page_number: usize,
    pub page_size: usize,
}

#[derive(Debug, Serialize)]
pub struct OrganizersResponse {
    pub organizers: Vec<Organizer<i32>>,
}

pub async fn create_organizer(
    Extension(request_id): Extension<Uuid>,
    Extension(user_id): Extension<UserID<i32>>,
    State(state): State<AppState>,
    Json(request): Json<OrganizerCreationRequest>,
) -> Result<Json<Organizer<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let organizer_repository = &*state.organizer_repository.read().await;
    let create_use_case = CreateOrganizerUseCase::new(organizer_repository, &logger);
    let user_repository = &*state.user_repository.read().await;
    let find_user_by_id_use_case = FindUserUseCase::new(user_repository, &logger);
    let search_result = find_user_by_id_use_case
        .execute(request_id, (user_id.clone(), UserRole::System, user_id))
        .await;
    let organizer_id = match search_result {
        Ok(Some(user)) => {
            let min_user_post_score = state.config.load().min_user_post_score;
            create_use_case
                .execute(request_id, (request, user, min_user_post_score))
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

    let find_use_case = FindOrganizerUseCase::new(organizer_repository, &logger);
    let organizer_option = find_use_case
        .execute(request_id, organizer_id)
        .await
        .map_err(AppError)?;

    match organizer_option {
        Some(organizer) => Ok(Json(organizer)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("organizer not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn find_organizer_by_id(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Path(raw_organizer_id): Path<i32>,
) -> Result<Json<Organizer<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let organizer_repository = &*state.organizer_repository.read().await;
    let organizer_id = OrganizerID::<i32>::new(raw_organizer_id);
    let find_use_case = FindOrganizerUseCase::new(organizer_repository, &logger);
    let organizer_option = find_use_case
        .execute(request_id, organizer_id)
        .await
        .map_err(AppError)?;

    match organizer_option {
        Some(organizer) => Ok(Json(organizer)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("organizer not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn get_organizers(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Query(params): Query<OrganizersParams>,
) -> Result<Json<OrganizersResponse>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let organizer_repository = &*state.organizer_repository.read().await;
    let search_use_case = SearchOrganizersUseCase::new(organizer_repository, &logger);
    let max_page_size = state.config.load().max_page_size;
    let organizers: Vec<Organizer<i32>> = search_use_case
        .execute(
            request_id,
            (
                params.name,
                params.page_number,
                params.page_size,
                max_page_size,
            ),
        )
        .await
        .map_err(AppError)?;
    let response = OrganizersResponse { organizers };
    Ok(Json(response))
}
