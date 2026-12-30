use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions::activity;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<activity::ActivitySummary>> {
    Ok(Json(activity::summary(user.id).await?))
}
