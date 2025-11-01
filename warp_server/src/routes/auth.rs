use crate::auth::{LoginRequest, LoginResponse, OTPRequest, OTPResponse};
use crate::AppState;
use domain::entities::identifiers::UserID;
use domain::entities::user::UserRole;
use hyper::HeaderMap;
use serde::Deserialize;
use serde_json::json;
// use std::convert::Infallible;
use uuid::Uuid;
use warp::{self, http::StatusCode, reject::Reject, Filter, Rejection}; //, Reply};

#[derive(Debug)]
pub struct AuthError;

impl Reject for AuthError {}

#[derive(Deserialize)]
pub struct RequestOTPQueryParams {
    otp_request_id: Option<String>,
}

pub async fn request_otp(
    request_id: Uuid,
    app_state: AppState,
    payload: OTPRequest,
    query_params: RequestOTPQueryParams,
) -> Result<impl warp::Reply, Rejection> {
    let user_repo = app_state.user_repository.clone();

    match app_state
        .auth_service
        .request_otp(
            &payload.username,
            user_repo,
            request_id,
            query_params.otp_request_id,
        )
        .await
    {
        Ok(response) => Ok(warp::reply::with_status(
            warp::reply::json(&response),
            StatusCode::OK,
        )),
        Err(e) => {
            let error_response = OTPResponse {
                success: false,
                message: format!("Internal server error: {}", e),
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error_response),
                StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}

pub async fn login(
    app_state: AppState,
    payload: LoginRequest,
    query_params: RequestOTPQueryParams,
) -> Result<impl warp::Reply, Rejection> {
    match app_state
        .auth_service
        .login(
            &payload.username,
            &payload.otp_code,
            query_params.otp_request_id,
        )
        .await
    {
        Ok(Some(login_response)) => Ok(warp::reply::with_status(
            warp::reply::json(&login_response),
            StatusCode::OK,
        )),
        Ok(None) => {
            let error_response = LoginResponse {
                token: "".to_string(),
                user_id: 0,
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error_response),
                StatusCode::UNAUTHORIZED,
            ))
        }
        Err(_e) => {
            let error_response = LoginResponse {
                token: "".to_string(),
                user_id: 0,
            };
            Ok(warp::reply::with_status(
                warp::reply::json(&error_response),
                StatusCode::INTERNAL_SERVER_ERROR,
            ))
        }
    }
}

pub async fn protected_route(request_id: Uuid) -> Result<impl warp::Reply, Rejection> {
    let response = json!({
        "message": "This is a protected route!",
        "status": "success",
        "request_id": request_id
    });

    Ok(warp::reply::json(&response))
}

pub fn auth_middleware(
    app_state: AppState,
) -> impl Filter<Extract = ((UserID<i32>, UserRole),), Error = Rejection> + Clone {
    warp::header::headers_cloned()
        .and(warp::any().map(move || app_state.clone()))
        .and_then(|headers: HeaderMap, app_state: AppState| async move {
            let token =
                extract_token_from_headers(&headers).ok_or(warp::reject::custom(AuthError))?;

            match app_state.auth_service.verify_token(&token) {
                Ok((user_id, user_role)) => Ok((user_id, user_role)),
                Err(_) => Err(warp::reject::custom(AuthError)),
            }
        })
}

fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get("authorization")?.to_str().ok()?;

    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
