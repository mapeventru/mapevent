use std::fmt;

use crate::auth::{LoginRequest, LoginResponse, OTPRequest, OTPResponse};

use crate::AppState;

use axum::extract::{FromRequest, Query};
use axum::response::Response;
use axum::{extract::Request, middleware::Next, Extension};
use axum::{
    extract::{Json, State},
    http::StatusCode,
    response::IntoResponse,
};
use hyper::HeaderMap;
use log::{debug, error, warn};
use serde::de::DeserializeOwned;
use serde::ser::Error;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RequestOTPQueryParams {
    otp_request_id: Option<String>,
}

pub async fn request_otp(
    Extension(request_id): Extension<Uuid>,
    State(app_state): State<AppState>,
    Query(query_params): Query<RequestOTPQueryParams>,
    Json(payload): Json<OTPRequest>,
) -> impl IntoResponse {
    let user_repo: std::sync::Arc<
        tokio::sync::RwLock<
            infrastructure::repositories::seaorm::seaorm_user_repository::SeaormUserRepository,
        >,
    > = app_state.user_repository;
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

#[derive(Debug)]
pub struct SerializationError(serde_json::Error);

impl fmt::Display for SerializationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Serialization error: {}", self.0)
    }
}

impl std::error::Error for SerializationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        self.source()
    }
}

impl IntoResponse for SerializationError {
    fn into_response(self) -> Response {
        error!("Serialization failed: {}", self.0);
        (axum::http::StatusCode::BAD_REQUEST, "Invalid request body").into_response()
    }
}

pub struct LoggingJson<T>(pub T);

impl<S, T> FromRequest<S> for LoggingJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = SerializationError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let bytes = axum::body::to_bytes(req.into_body(), 1024 * 1024)
            .await
            .map_err(|err| {
                error!("Failed to read request body: {}", err);
                SerializationError(serde_json::Error::custom("Failed to read body"))
            })?;

        if bytes.is_empty() {
            warn!("Empty request body received");
            return Err(SerializationError(serde_json::Error::custom("Empty body")));
        }

        match serde_json::from_slice(&bytes) {
            Ok(value) => Ok(LoggingJson(value)),
            Err(err) => {
                // Log detailed information about the failure
                let body_str = String::from_utf8_lossy(&bytes);
                error!("JSON deserialization failed: {}\nBody: {}", err, body_str);
                Err(SerializationError(err))
            }
        }
    }
}

#[axum::debug_handler]
pub async fn login(
    State(app_state): State<AppState>,
    Query(query_params): Query<RequestOTPQueryParams>,
    LoggingJson(payload): LoggingJson<LoginRequest>,
) -> impl IntoResponse {
    log::debug!(
        "username: {}; otp_code: {}",
        &payload.username,
        &payload.otp_code
    );
    match app_state
        .auth_service
        .login(
            &payload.username,
            &payload.otp_code,
            query_params.otp_request_id,
        )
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
    debug!("auth_header: {}", auth_header);

    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
