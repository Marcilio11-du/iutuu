use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Valid, ValidatesRequest};

use crate::actions::settings;
use crate::models::User;
use crate::policies::SettingsPolicy;

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::view, ()).await?;

    let registration_open = settings::registration_open().await?;

    Ok(inertia::render(
        "settings/Show",
        props! { registrationOpen => registration_open },
    ))
}

#[laravel::input]
pub struct UpdateSettings {
    #[serde(default)]
    pub registration_open: bool,
    #[transform(lowercase)]
    #[validate(required, one_of("registo"))]
    pub confirmation: String,
}

impl ValidatesRequest for UpdateSettings {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authorize(SettingsPolicy::update, ()).await?;

        Ok(true)
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSettings>,
) -> laravel::Result<Redirect> {
    settings::set_registration_open(form.registration_open).await?;

    tracing::info!(
        user.id = user.id,
        registration_open = form.registration_open,
        "Chave de registo alterada"
    );

    Ok(Redirect::to("/settings"))
}
