use crate::{AppError, AppState};
use server_common::auth::service::{RequestOTP, VerifyOTPRequest, VerifyPasswordRequest};

use axum::extract::Query;
use axum::response::Response;
use axum::{extract::Request, middleware::Next, Extension};
use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use hyper::HeaderMap;
use log::{debug, error};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RequestOTPQueryParams {
    otp_request_id: Option<String>,
}

pub async fn request_otp(
    Extension(request_id): Extension<Uuid>,
    State(app_state): State<AppState>,
    Query(query_params): Query<RequestOTPQueryParams>,
    Json(payload): Json<RequestOTP>,
) -> impl IntoResponse {
    let user_repo = app_state.user_repository;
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
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(e) => AppError(e).into_response(),
    }
}

// #[axum::debug_handler]
pub async fn verify_otp(
    State(app_state): State<AppState>,
    Query(query_params): Query<RequestOTPQueryParams>,
    Json(payload): Json<VerifyOTPRequest>,
) -> impl IntoResponse {
    // log::debug!(
    //     "username: {}; otp_code: {}",
    //     &payload.username,
    //     &payload.otp_code
    // );
    match app_state
        .auth_service
        .verify_otp(
            &payload.username,
            &payload.otp_code,
            query_params.otp_request_id,
        )
        .await
    {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(e) => AppError(e).into_response(),
    }
}

// #[axum::debug_handler]
pub async fn verify_password(
    State(app_state): State<AppState>,
    // Query(query_params): Query<PasswordVerifyQueryParams>,
    Json(payload): Json<VerifyPasswordRequest>,
) -> impl IntoResponse {
    // log::debug!(
    //     "user_id: {}; password: {}",
    //     &payload.user_id,
    //     &payload.password
    // );
    match app_state
        .auth_service
        .verify_password(payload.user_id, &payload.password)
        .await
    {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(e) => AppError(e).into_response(),
    }
}

// #[axum::debug_middleware]
pub async fn auth_middleware(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = match extract_token_from_headers(&headers).ok_or(StatusCode::UNAUTHORIZED) {
        Ok(token) => token,
        Err(e) => {
            error!("error: no token in header");
            return Err(e);
        }
    };

    match app_state.auth_service.verify_token(&token) {
        Ok((user_id, user_role)) => {
            request.extensions_mut().insert(user_id);
            request.extensions_mut().insert(user_role);
            let response = next.run(request).await;
            Ok(response)
        }
        Err(e) => {
            error!("error: token not verified: {}", e);
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get("authorization")?.to_str().ok()?;
    debug!("auth_header: {}", auth_header);

    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
