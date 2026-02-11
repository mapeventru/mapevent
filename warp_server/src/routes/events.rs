use crate::{AppError, AppState, CategoriesResponse, CategoryItem};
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
use domain::entities::event::EventFilter;
use domain::entities::identifiers::{EventID, UserID};
// use domain::entities::pagination::PaginationResponse;
use domain::entities::user::UserRole;
use domain::errors::ErrorHandlingUtils;
// use hyper::body::Body;
use infrastructure::logging::logger::LogLogger;
// use std::convert::Infallible;
use std::path::PathBuf;
// use std::str::FromStr;
use std::sync::atomic::Ordering;
use tokio::fs::File;
use uuid::Uuid;
// use warp::reply::Response;
use warp::{
    self,
    http::{HeaderValue, Response as WarpResponse},
    // hyper::body::Body,
    Rejection,
    // Reply,
};
// use warp::{http::Response, Filter};

// // Warp middleware for extracting user info from auth
// pub fn with_auth() -> impl warp::Filter<Extract = (UserID<i32>, UserRole), Error = Rejection> + Clone
// {
//     // You'll need to implement the actual JWT extraction and validation logic here
//     // This is a placeholder - replace with your actual auth logic
//     warp::any().and_then(|| async {
//         // Extract and validate JWT token from headers
//         // For now, returning placeholder values
//         Ok::<(UserID<i32>, UserRole), Rejection>((
//             UserID(1),      // Replace with actual user ID extraction
//             UserRole::User, // Replace with actual role extraction
//         ))
//     })
// }

pub async fn search_events(
    request_id: Uuid,
    state: AppState,
    filter: EventFilter<i32>,
) -> Result<impl warp::Reply, Rejection> {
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
    let result: SearchEventsResults<i32> = search_use_case
        .execute(request_id, (filter, max_radius, max_page_size))
        .await
        .map_err(|e| warp::reject::custom(AppError(e)))?;

    // let pagination = PaginationResponse {
    //     current_page,
    //     last_page,
    // };
    // let response = EventsResponse {
    //     events: result.events,
    //     pagination: result.pagination,
    // };
    Ok(warp::reply::json(&result))
}

pub async fn create_event(
    request_id: Uuid,
    (user_id, _user_role): (UserID<i32>, UserRole),
    state: AppState,
    creation_request: EventCreationRequest,
) -> Result<impl warp::Reply, Rejection> {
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
                .map_err(|e| warp::reject::custom(AppError(e)))?
        }
        Ok(_) => {
            let err = ErrorHandlingUtils::not_found_error("user-creator not found", None);
            return Err(warp::reject::custom(AppError(err)));
        }
        Err(e) => {
            return Err(warp::reject::custom(AppError(e)));
        }
    };

    Ok(warp::reply::json(&event_id))
}

pub async fn edit_event(
    event_id: i32,
    request_id: Uuid,
    (user_id, user_role): (UserID<i32>, UserRole),
    state: AppState,
    edit_request: EventEditRequest,
) -> Result<impl warp::Reply, Rejection> {
    let event_id = EventID::new(event_id); //from_str(&event_id).map_err(|e| warp::reject::custom(AppError(e)))?;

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
            return Err(warp::reject::custom(AppError(e)));
        }
    };

    Ok(warp::reply::json(&event_id))
}

pub async fn serve_event_image(image_name: String) -> Result<impl warp::Reply, Rejection> {
    if image_name.contains("..") || image_name.contains('/') {
        let err = ErrorHandlingUtils::not_found_error("image not found", None);
        return Err(warp::reject::custom(AppError(err)));
    }

    let path = PathBuf::from("./event_images").join(&image_name);
    let file = File::open(&path).await.map_err(|_| {
        let err = ErrorHandlingUtils::not_found_error("images folder not found", None);
        warp::reject::custom(AppError(err))
    })?;

    // Read file into bytes
    use tokio::io::AsyncReadExt;
    let mut contents = Vec::new();
    let mut async_file = file;
    async_file.read_to_end(&mut contents).await.map_err(|_| {
        let err = ErrorHandlingUtils::application_error("failed to read image file", None);
        warp::reject::custom(AppError(err))
    })?;

    // let mut response = WarpResponse::new(Body::from(contents));
    let response = WarpResponse::builder()
        .header(warp::http::header::CONTENT_TYPE, "image/jpeg")
        .header(
            warp::http::header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=86400"),
        )
        .body(contents)
        .map_err(|_| {
            let err = ErrorHandlingUtils::application_error("failed to create response", None);
            warp::reject::custom(AppError(err))
        })?;

    // response.headers_mut().insert(
    //     warp::http::header::CONTENT_TYPE,
    //     HeaderValue::from_static("image/jpeg"),
    // );
    // response.headers_mut().insert(
    //     warp::http::header::CACHE_CONTROL,
    //     HeaderValue::from_static("public, max-age=86400"),
    // );

    Ok(response)
}

pub async fn get_categories(
    request_id: Uuid,
    state: AppState,
) -> Result<impl warp::Reply, Rejection> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let category_repository = &*state.category_repository.read().await;
    let use_case = GetAllCategoriesUseCase::new(category_repository, &logger);

    let categories = use_case
        .execute(request_id, ())
        .await
        .map_err(|e| warp::reject::custom(AppError(e)))?
        .inner
        .into_iter()
        .map(|i| CategoryItem { id: i.0, name: i.1 })
        .collect();

    let response = CategoriesResponse { categories };
    Ok(warp::reply::json(&response))
}

pub async fn find_event(
    event_id: i32,
    request_id: Uuid,
    state: AppState,
) -> Result<impl warp::Reply, Rejection> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let find_use_case = FindEventUseCase::new(event_repository, &logger);

    // let event_id = EventID::from_str(&event_id).map_err(|e| warp::reject::custom(AppError(e)))?;
    let event_id = EventID::new(event_id);

    let event_option = find_use_case
        .execute(request_id, event_id)
        .await
        .map_err(|e| warp::reject::custom(AppError(e)))?;

    match event_option {
        Some(event) => Ok(warp::reply::json(&event)),
        None => {
            let err = ErrorHandlingUtils::not_found_error("event not found", None);
            Err(warp::reject::custom(AppError(err)))
        }
    }
}

pub async fn delete_event(
    event_id: i32,
    request_id: Uuid,
    (_user_id, user_role): (UserID<i32>, UserRole),
    state: AppState,
) -> Result<impl warp::Reply, Rejection> {
    let rate = state.sampler.sample_rate.load(Ordering::Relaxed);
    let logger = LogLogger::new(rate).map_err(AppError)?;
    let event_repository = &*state.event_repository.read().await;
    let remove_use_case = RemoveEventUseCase::new(event_repository, &logger);

    let event_id = EventID::new(event_id); //from_str(&event_id).map_err(|e| warp::reject::custom(AppError(e)))?;

    let event_id = remove_use_case
        .execute(request_id, (user_role, event_id))
        .await
        .map_err(|e| warp::reject::custom(AppError(e)))?;

    Ok(warp::reply::json(&event_id))
}
