use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::user::edit_user_use_case::EditUserUseCase;
use application::use_cases::user::find_user_use_case::FindUserUseCase;
use application::use_cases::user::remove_user_use_case::RemoveUserUseCase;
use axum::extract::{Json, Path, State};
use axum::Extension;
use domain::dto::requests::user::UserEditRequest;
use domain::entities::identifiers::UserID;
use domain::entities::user::{User, UserRole};
// use domain::errors::ErrorHandlingUtils;
use infrastructure::logging::logger::LogLogger;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use uuid::Uuid;

// #[axum::debug_handler]
pub async fn edit_user(
    Extension(request_id): Extension<Uuid>,
    Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(raw_user_id): Path<String>,
    Json(edit_request): Json<UserEditRequest>,
) -> Result<Json<UserID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let user_repository = &*state.user_repository.read().await;
    let edit_use_case = EditUserUseCase::new(user_repository, &logger);

    let user_id = UserID::from_str(&raw_user_id).map_err(|_e| AppError::UnprocessableContent)?;

    let user_id = edit_use_case
        .execute(request_id, (user_role, user_id, edit_request))
        .await
        .map_err(|_e| AppError::InternalServerError)?;

    let response = user_id;
    Ok(Json(response))
}

pub async fn find_user(
    Extension(request_id): Extension<Uuid>,
    Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<User<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let user_repository = &*state.user_repository.read().await;
    let find_use_case = FindUserUseCase::new(user_repository, &logger);

    let user_id = UserID::<i32>::from_str(&user_id).map_err(|_e| AppError::UnprocessableContent)?;

    let user_option = find_use_case
        .execute(request_id, (user_role, user_id))
        .await
        .map_err(|_e| AppError::NotFound)?;

    match user_option {
        Some(user) => Ok(Json(user)),
        None => Err(AppError::NotFound),
    }
}

pub async fn delete_user(
    Extension(request_id): Extension<Uuid>,
    Extension(operator_id): Extension<UserID<i32>>,
    Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<UserID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let user_repository = &*state.user_repository.read().await;
    let remove_use_case = RemoveUserUseCase::new(user_repository, &logger);

    let user_id = UserID::<i32>::from_str(&user_id).map_err(|_e| {
        // let err_msg = format!("'{}'", e.message);
        // ErrorHandlingUtils::client_error(&err_msg, Some(Box::new(e)))
        AppError::UnprocessableContent
    })?;

    let user_id = remove_use_case
        .execute(request_id, (operator_id, user_role, user_id))
        .await
        .map_err(|_e| AppError::NotFound)?;

    let response = user_id;
    Ok(Json(response))
}
