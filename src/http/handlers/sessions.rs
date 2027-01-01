use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::sessions::{SessionError, enforce_limit};
use crate::http::handlers::welcome;
use crate::models::User;

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Page> {
    let registration_open = crate::actions::settings::registration_open().await?;

    Ok(inertia::render(
        "auth/Login",
        props! { registrationOpen => registration_open },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn store(auth: Auth<User>, session: Session, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.email.to_lowercase(), form.request().ip());

    rate_limit::check(&key, limit).await??;

    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "Email ou palavra-passe incorrectos");
    };

    if !user.active {
        rate_limit::hit(&key, limit).await?;
        invalid!(email => "Esta conta está desactivada. Fala com o administrador.");
    }

    auth.login(&user).await?;

    if let Err(error) = enforce_limit(user.id, &session.id()).await {
        let _ = session.invalidate();
        if matches!(
            error.downcast_ref::<SessionError>(),
            Some(SessionError::AccountInactive)
        ) {
            invalid!(email => "Esta conta está desactivada. Fala com o administrador.");
        }
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(welcome::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
