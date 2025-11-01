use crate::{AppError, AppState};
use application::use_cases::interfaces::AbstractUseCase;
use application::use_cases::subscription::create_subscription_use_case::CreateSubscriptionUseCase;
use application::use_cases::subscription::get_subscriptions_last_page_use_case::GetSubscriptionsLastPageUseCase;
use application::use_cases::subscription::remove_subscription_use_case::RemoveSubscriptionUseCase;
use application::use_cases::subscription::search_subscriptions_use_case::{
    SearchSubscriptionsUseCase, SubscriptionSearchRequest, SubscriptionSearchResponse,
};
use axum::extract::{Json, Path, State};
use axum::Extension;
use domain::dto::requests::subscription::SubscriptionCreationRequest;
use domain::entities::identifiers::{SubscriptionID, UserID};
use domain::entities::pagination::PaginationResponse;
use domain::entities::user::UserRole;
use infrastructure::logging::logger::LogLogger;
use std::str::FromStr;
use std::sync::atomic::Ordering;
use uuid::Uuid;

pub async fn create_subscription(
    Extension(request_id): Extension<Uuid>,
    Extension(operator_id): Extension<UserID<i32>>,
    // Extension(user_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path(raw_user_id): Path<String>,
    Json(creation_request): Json<SubscriptionCreationRequest>,
) -> Result<Json<SubscriptionID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let subscription_repository = &*state.subscription_repository.read().await;
    let use_case = CreateSubscriptionUseCase::new(subscription_repository, &logger);
    let user_id = UserID::from_str(&raw_user_id).map_err(|e| AppError(e))?;
    let sub_id = use_case
        .execute(request_id, (creation_request, operator_id, user_id))
        .await
        .map_err(|e| AppError(e))?;

    let response = sub_id;
    Ok(Json(response))
}

// pub async fn find_subscription(
//     Extension(request_id): Extension<Uuid>,
//     Extension(operator_role): Extension<UserRole>,
//     Extension(operator_id): Extension<UserID<i32>>,
//     State(state): State<AppState>,
//     Path((user_id, sub_id)): Path<(String, String)>,
// ) -> Result<Json<Subscription<i32>>, AppError> {
//     let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
//     let logger = LogLogger::new(rate).unwrap();
//     let subscription_repository = &*state.subscription_repository.read().await;
//     let find_use_case = FindSubscriptionUseCase::new(subscription_repository, &logger);
//     let user_id = UserID::<i32>::from_str(&user_id).map_err(|e| AppError(e))?;
//     let sub_id = SubscriptionID::<i32>::from_str(&sub_id).map_err(|e| AppError(e))?;
//     let subscription_option = find_use_case
//         .execute(request_id, (sub_id, operator_role, operator_id, user_id))
//         .await
//         .map_err(|e| AppError(e))?;
//     match subscription_option {
//         Some(subscription) => Ok(Json(subscription)),
//         None => {
//             let err = ErrorHandlingUtils::not_found_error("subscription not found", None);
//             Err(AppError(err))
//         }
//     }
// }

pub async fn search_subscriptions(
    Extension(request_id): Extension<Uuid>,
    Extension(operator_role): Extension<UserRole>,
    Extension(operator_id): Extension<UserID<i32>>,
    State(state): State<AppState>,
    Json(request): Json<SubscriptionSearchRequest<i32>>,
) -> Result<Json<SubscriptionSearchResponse<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let subscription_repository = &*state.subscription_repository.read().await;
    let get_last_page_use_case =
        GetSubscriptionsLastPageUseCase::new(subscription_repository, &logger);
    let search_use_case = SearchSubscriptionsUseCase::new(subscription_repository, &logger);
    let current_page = request.pagination.current_page;
    let max_page_size = state.config.load().max_page_size;
    let last_page = get_last_page_use_case
        .execute(request_id, (request.pagination.page_size, max_page_size))
        .await
        .map_err(|e| AppError(e))?;
    let subscriptions = search_use_case
        .execute(
            request_id,
            (request, operator_role, operator_id, max_page_size),
        )
        .await
        .map_err(|e| AppError(e))?;

    let pagination = PaginationResponse {
        current_page,
        last_page,
    };
    let response = SubscriptionSearchResponse {
        subscriptions,
        pagination,
    };
    Ok(Json(response))
}

pub async fn delete_subscription(
    Extension(request_id): Extension<Uuid>,
    Extension(operator_id): Extension<UserID<i32>>,
    Extension(operator_role): Extension<UserRole>,
    State(state): State<AppState>,
    Path((user_id, sub_id)): Path<(String, String)>,
) -> Result<Json<SubscriptionID<i32>>, AppError> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).unwrap();
    let subscription_repository = &*state.subscription_repository.read().await;
    let remove_use_case = RemoveSubscriptionUseCase::new(subscription_repository, &logger);

    let user_id = UserID::<i32>::from_str(&user_id).map_err(|e| AppError(e))?;
    let sub_id = SubscriptionID::<i32>::from_str(&sub_id).map_err(|e| AppError(e))?;

    let user_id = remove_use_case
        .execute(request_id, (sub_id, operator_role, operator_id, user_id))
        .await
        .map_err(|e| AppError(e))?;

    let response = user_id;
    Ok(Json(response))
}
