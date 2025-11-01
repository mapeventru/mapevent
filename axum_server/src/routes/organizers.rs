use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::organizer::create_organizer_use_case::CreateOrganizerUseCase;
use application::use_cases::organizer::find_organizer_use_case::FindOrganizerUseCase;
use application::use_cases::organizer::get_organizers_last_page_use_case::GetOrganizersLastPageUseCase;
use application::use_cases::organizer::search_organizers_use_case::{
    OrganizerSearchRequest, OrganizerSearchResponse, SearchOrganizersUseCase,
};
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use axum::extract::{Json, Path, State};
use axum::Extension;
use domain::dto::requests::organizer::OrganizerCreationRequest;
use domain::entities::identifiers::{OrganizerID, UserID};
use domain::entities::organizer::Organizer;
use domain::entities::pagination::PaginationResponse;
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
use infrastructure::logging::logger::LogLogger;
use std::sync::atomic::Ordering;
use uuid::Uuid;

pub async fn create_organizer(
    Extension(request_id): Extension<Uuid>,
    Extension(user_id): Extension<UserID<i32>>,
    State(state): State<AppState>,
    Json(request): Json<OrganizerCreationRequest>,
) -> Result<Json<Organizer<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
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

    let find_use_case = FindOrganizerUseCase::new(organizer_repository, &logger);
    let organizer_option = find_use_case
        .execute(request_id, organizer_id)
        .await
        .map_err(|e| AppError(e))?;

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
    let logger = LogLogger::new(rate).unwrap();
    let organizer_repository = &*state.organizer_repository.read().await;
    let organizer_id = OrganizerID::<i32>::new(raw_organizer_id);
    let find_use_case = FindOrganizerUseCase::new(organizer_repository, &logger);
    let organizer_option = find_use_case
        .execute(request_id, organizer_id)
        .await
        .map_err(|e| AppError(e))?;

    match organizer_option {
        Some(organizer) => Ok(Json(organizer)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("organizer not found", None);
            Err(AppError(err))
        }
    }
}

pub async fn search_organizers(
    Extension(request_id): Extension<Uuid>,
    State(state): State<AppState>,
    Json(search_request): Json<OrganizerSearchRequest>,
) -> Result<Json<OrganizerSearchResponse<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let organizer_repository = &*state.organizer_repository.read().await;
    let get_last_page_use_case = GetOrganizersLastPageUseCase::new(organizer_repository, &logger);
    let search_use_case = SearchOrganizersUseCase::new(organizer_repository, &logger);
    let current_page = search_request.pagination.current_page;
    let max_page_size = state.config.load().max_page_size;
    let last_page = get_last_page_use_case
        .execute(
            request_id,
            (search_request.pagination.page_size, max_page_size),
        )
        .await
        .map_err(|e| AppError(e))?;
    let organizers = search_use_case
        .execute(request_id, (search_request, max_page_size))
        .await
        .map_err(|e| AppError(e))?;

    let pagination = PaginationResponse {
        // page_size: search_results.page_size,
        current_page,
        last_page,
    };
    let response = OrganizerSearchResponse {
        organizers,
        pagination,
    };
    Ok(Json(response))
}
