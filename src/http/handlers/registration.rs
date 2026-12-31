use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Valid, ValidatesRequest, invalid};

use crate::actions::accounts::{AccountOrigin, CreateAccountError, NewAccount};
use crate::actions::settings;
use crate::models::User;

pub async fn create() -> laravel::Result<Page> {
    if !settings::registration_open().await? {
        laravel::abort!(404);
    }

    Ok(inertia::render("auth/Register", props! {}))
}

#[laravel::input]
pub struct Registration {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

impl ValidatesRequest for Registration {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        if !settings::registration_open().await? {
            laravel::abort!(404);
        }

        Ok(true)
    }
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = match crate::actions::accounts::create_account(
        AccountOrigin::Registration,
        NewAccount {
            name: form.name,
            email: form.email,
            password: form.password,
        },
    )
    .await
    {
        Ok(user) => user,
        Err(error)
            if matches!(
                error.downcast_ref::<CreateAccountError>(),
                Some(CreateAccountError::EmailTaken)
            ) =>
        {
            invalid!(email => "Este email já está registado.");
        }
        Err(error) => return Err(error),
    };

    auth.login(&user).await?;

    if let Err(error) = crate::actions::sessions::enforce_limit(user.id, &session.id()).await {
        let _ = session.invalidate();
        return Err(error);
    }

    Ok(Redirect::intended(crate::http::handlers::welcome::show, ()))
}
