use crate::auth::{LoginRequest, LoginResponse, OTPRequest, OTPResponse};

use crate::AppState;

use axum::response::Response;
use axum::{extract::Request, middleware::Next, Extension};
use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use hyper::HeaderMap;
use serde_json::json;
use uuid::Uuid;

pub async fn request_otp(
    Extension(request_id): Extension<Uuid>,
    State(app_state): State<AppState>,
    Json(payload): Json<OTPRequest>,
) -> impl IntoResponse {
    let user_repo: std::sync::Arc<
        tokio::sync::RwLock<
            infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
        >,
    > = app_state.user_repository;
    match app_state
        .auth_service
        .request_otp(&payload.username, user_repo, request_id)
        .await
    {
        Ok(response) => (StatusCode::OK, Json(response)),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(OTPResponse {
                success: false,
                message: format!("Internal server error: {}", e),
            }),
        ),
    }
}

pub async fn login(
    State(app_state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {
    match app_state
        .auth_service
        .login(&payload.username, &payload.otp_code)
        .await
    {
        Ok(Some(login_response)) => (StatusCode::OK, Json(login_response)),
        Ok(None) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                token: "".to_string(),
                user_id: 0,
            }),
        ),
        Err(_e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(LoginResponse {
                token: "".to_string(),
                user_id: 0,
            }),
        ),
    }
}

pub async fn protected_route(request: Request) -> impl IntoResponse {
    let request_id = request.extensions().get::<Uuid>().unwrap();
    Json(json!({
        "message": "This is a protected route!",
        "status": "success",
        "request_id": request_id
    }))
}

#[axum::debug_middleware]
pub async fn auth_middleware(
    State(app_state): State<AppState>,
    headers: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = extract_token_from_headers(&headers).ok_or(StatusCode::UNAUTHORIZED)?;

    // let app_state: &AppState = request
    //     .extensions()
    //     .get()
    //     .expect("AppState missing from request extensions");

    match app_state.auth_service.verify_token(&token) {
        Ok((user_id, user_role)) => {
            request.extensions_mut().insert(user_id);
            request.extensions_mut().insert(user_role);
            let response = next.run(request).await;
            Ok(response)
        }
        Err(_) => Err(StatusCode::UNAUTHORIZED),
    }
}

fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth_header = headers.get("authorization")?.to_str().ok()?;

    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
