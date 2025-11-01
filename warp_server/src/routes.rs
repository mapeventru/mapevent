pub mod auth;
pub mod events;
// pub mod locations;
// pub mod organizers;
// pub mod users;
// use std::convert::Infallible;

// use uuid::Uuid;
// use warp::{self, Filter};

// // #[axum::debug_middleware]
// pub async fn attach_request_id(mut req: Request, next: Next) -> Response {
//     let request_id = Uuid::new_v4();
//     req.extensions_mut().insert(request_id);
//     next.run(req).await
// }

// pub fn attach_request_id() -> impl warp::Filter<Extract = (Uuid,), Error = Infallible> + Clone {
//     warp::any().map(|| Uuid::new_v4())
// }
