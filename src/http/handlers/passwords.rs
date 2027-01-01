use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::models::User;

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    form: ValidRequest<ForgotPassword>,
) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("forgot-password:{}|{}", form.email, form.request().ip());

    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "Se o email existir, enviámos instruções."))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    pub email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/ResetPassword", props! { "token" => token, "email" => email })
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    pub token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn reset_password(
    passwords: Passwords<User>,
    form: ValidRequest<ResetPassword>,
) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("reset-password:{}|{}", form.email, form.request().ip());

    rate_limit::check(&key, limit).await??;

    let user = match passwords.reset(&form.email, &form.token, &form.password).await {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };
    rate_limit::clear(&key).await?;

    crate::actions::sessions::revoke_all(user.id).await?;

    Ok(Redirect::to("/login").with("status", "A tua palavra-passe foi redefinida."))
}
