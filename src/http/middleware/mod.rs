mod handle_inertia_requests;
mod revoked_session;
mod worker_auth;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use revoked_session::detect_revoked_session;
pub use worker_auth::require_worker_token;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
