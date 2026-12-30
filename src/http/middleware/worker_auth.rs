use laravel::http::{Next, Request, Response, middleware};

use crate::config::services::Worker;

#[middleware]
pub async fn require_worker_token(request: Request, next: Next) -> laravel::Result<Response> {
    let expected = laravel::config()
        .section::<Worker>()
        .token
        .clone()
        .filter(|token| !token.is_empty());

    match (expected, request.bearer_token()) {
        (Some(expected), Some(presented)) if expected == presented => Ok(next.run(request).await),
        _ => laravel::abort!(401, "Token do worker inválido."),
    }
}
