use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};

use crate::actions::ai_keys::{self, AiKeyStatus, GoogleKeyError, is_gemini_key_format};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreAiKey {
    #[serde(alias = "key", alias = "apiKey")]
    #[validate(required, max_length(100))]
    pub api_key: String,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<AiKeyStatus>> {
    Ok(Json(ai_keys::status(user.id).await?))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreAiKey>,
) -> laravel::Result<Json<AiKeyStatus>> {
    let key = form.api_key.trim();
    if !is_gemini_key_format(key) {
        invalid!(api_key => "A chave tem de ter o formato do Google AI Studio.");
    }

    match ai_keys::validate_google_key(key).await {
        Ok(()) => {}
        Err(GoogleKeyError::Invalid) => {
            invalid!(api_key => "Chave inválida. Confirma que copiaste a chave certa do Google AI Studio.");
        }
        Err(GoogleKeyError::Quota) => {
            laravel::abort!(429, "A quota do Google AI Studio está esgotada. Tenta mais tarde.");
        }
        Err(GoogleKeyError::Network) => {
            laravel::abort!(503, "Não foi possível contactar o Google AI Studio.");
        }
    }

    ai_keys::store_validated(user.id, key).await?;

    Ok(Json(ai_keys::status(user.id).await?))
}

pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<NoContent> {
    ai_keys::remove(user.id).await?;
    Ok(NoContent)
}
