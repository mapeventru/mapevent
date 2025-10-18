pub mod auth;
pub mod events;
pub mod locations;
pub mod organizers;
pub mod users;

use axum::response::Response;
use axum::{extract::Request, middleware::Next};
use uuid::Uuid;

// #[axum::debug_middleware]
pub async fn attach_request_id(mut req: Request, next: Next) -> Response {
    let request_id = Uuid::new_v4();
    req.extensions_mut().insert(request_id);
    next.run(req).await
}
