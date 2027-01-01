use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Sometimes, Valid, invalid};

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "profile/Show",
        props! {
            user => serde_json::json!({ "name": user.name, "email": user.email }),
        },
    )
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = user))]
    pub email: Sometimes<String>,
    #[validate(required_with(password), current_password)]
    pub current_password: Option<Password>,
    #[validate(password, confirmed)]
    pub password: Option<Password>,
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if let Some(password) = form.password.as_ref() {
        auth.update_password(password).await?;
        crate::actions::sessions::revoke_all(user.id).await?;
    }

    let name = form
        .name
        .present()
        .map(|value| value.trim().to_owned())
        .unwrap_or_else(|| user.name.clone());
    let email = form
        .email
        .present()
        .map(|value| value.trim().to_owned())
        .unwrap_or_else(|| user.email.clone());

    if email != user.email && form.current_password.is_none() {
        invalid!(current_password => "The password is incorrect.");
    }

    update!(user {
        name: name,
        email: email
    })
    .await?;

    Ok(Redirect::to("/profile").with("status", "Perfil actualizado."))
}
