use laravel::db::{self, col};
use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn detect_revoked_session(request: Request, next: Next) -> laravel::Result<Response> {
    let Some(id) = request.cookie(&laravel::config().session.cookie) else {
        return Ok(next.run(request).await);
    };

    let revoked = db::table("sessions")
        .filter(col("id").eq(&id) & col("revoked_at").is_not_null())
        .exists()
        .await?;

    if !revoked {
        return Ok(next.run(request).await);
    }

    let session = request.session()?;
    session.invalidate()?;
    session.put("sessionRevoked", true);

    if request.path() == "/login" {
        return Ok(next.run(request).await);
    }

    Ok(Redirect::to("/login").into_response())
}
