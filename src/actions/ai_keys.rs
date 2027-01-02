use std::time::Duration;

use aes_gcm::aead::{Aead, Generate, KeyInit};
use aes_gcm::aes::cipher::consts::U12;
use aes_gcm::{Aes256Gcm, Nonce};
use laravel::db::{self, col};
use laravel::http::client;
use laravel::model::{create, update};
use serde::Serialize;

use crate::config::services::AiKeys;
use crate::models::AiKey;

const KEY_PREFIX: &str = "AIza";
const KEY_LENGTH: usize = 39;
const GEMINI_MODELS_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoogleKeyError {
    Invalid,
    Quota,
    Network,
}

impl GoogleKeyError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::Invalid => "A chave não foi aceite pelo Google AI Studio.",
            Self::Quota => "A quota do Google AI Studio está esgotada. Tenta mais tarde.",
            Self::Network => "Não foi possível contactar o Google AI Studio.",
        }
    }
}

pub fn is_gemini_key_format(key: &str) -> bool {
    key.len() == KEY_LENGTH
        && key.starts_with(KEY_PREFIX)
        && key[KEY_PREFIX.len()..]
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '-')
}

fn decode_hex(input: &str) -> Option<Vec<u8>> {
    let raw = input.as_bytes();
    if !raw.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(raw.len() / 2);
    for &[high, low] in raw.as_chunks::<2>().0 {
        let high = (high as char).to_digit(16)?;
        let low = (low as char).to_digit(16)?;
        bytes.push(((high << 4) | low) as u8);
    }
    Some(bytes)
}

fn encode_hex(input: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(input.len() * 2);
    for byte in input {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}

pub struct EncryptedKey {
    pub ciphertext: String,
    pub nonce: String,
    pub key_id: String,
}

pub struct KeyCipher {
    key: [u8; 32],
    key_id: String,
}

impl KeyCipher {
    pub fn from_hex(hex: &str, key_id: impl Into<String>) -> laravel::Result<Self> {
        let bytes = decode_hex(hex.trim())
            .ok_or_else(|| laravel::Error::msg("AI_KEY_MASTER_KEY tem de estar em hexadecimal."))?;
        let key: [u8; 32] = bytes
            .try_into()
            .map_err(|_| laravel::Error::msg("AI_KEY_MASTER_KEY tem de ter 32 bytes (64 caracteres hexadecimais)."))?;
        Ok(Self {
            key,
            key_id: key_id.into(),
        })
    }

    pub fn from_config(config: &AiKeys) -> laravel::Result<Self> {
        let raw = config
            .master_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("AI_KEY_MASTER_KEY não está definida."))?;
        let key_id = if config.key_id.trim().is_empty() {
            "v1"
        } else {
            config.key_id.trim()
        };
        Self::from_hex(raw, key_id)
    }

    pub fn current_key_id(&self) -> &str {
        &self.key_id
    }

    pub fn encrypt(&self, plaintext: &str) -> laravel::Result<EncryptedKey> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|_| laravel::Error::msg("Não foi possível iniciar a cifra."))?;
        let nonce = Nonce::<U12>::generate();
        let ciphertext = cipher
            .encrypt(&nonce, plaintext.as_bytes())
            .map_err(|_| laravel::Error::msg("Não foi possível cifrar a chave."))?;
        Ok(EncryptedKey {
            ciphertext: encode_hex(&ciphertext),
            nonce: encode_hex(&nonce),
            key_id: self.key_id.clone(),
        })
    }

    pub fn decrypt(&self, nonce_hex: &str, ciphertext_hex: &str) -> laravel::Result<String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|_| laravel::Error::msg("Não foi possível iniciar a cifra."))?;
        let nonce_bytes = decode_hex(nonce_hex).ok_or_else(|| laravel::Error::msg("O nonce guardado não é válido."))?;
        let ciphertext =
            decode_hex(ciphertext_hex).ok_or_else(|| laravel::Error::msg("O texto cifrado guardado não é válido."))?;
        let nonce = Nonce::<U12>::try_from(nonce_bytes.as_slice())
            .map_err(|_| laravel::Error::msg("O nonce guardado não tem o tamanho certo."))?;
        let plaintext = cipher
            .decrypt(&nonce, ciphertext.as_slice())
            .map_err(|_| laravel::Error::msg("Não foi possível decifrar a chave guardada."))?;
        String::from_utf8(plaintext).map_err(|_| laravel::Error::msg("A chave guardada não é texto válido."))
    }
}

pub fn cipher_from_config() -> laravel::Result<KeyCipher> {
    let config = laravel::config();
    let section = config.section::<AiKeys>();
    KeyCipher::from_config(section)
}

pub async fn validate_google_key(key: &str) -> Result<(), GoogleKeyError> {
    let response = client::get(GEMINI_MODELS_URL)
        .header("x-goog-api-key", key)
        .accept_json()
        .timeout(Duration::from_secs(15))
        .await
        .map_err(|_| GoogleKeyError::Network)?;

    match response.status().as_u16() {
        200 => Ok(()),
        400 | 401 | 403 => Err(GoogleKeyError::Invalid),
        429 => Err(GoogleKeyError::Quota),
        _ => Err(GoogleKeyError::Network),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiKeyStatus {
    pub configured: bool,
    pub last4: Option<String>,
    pub validated_at: Option<laravel::time::Timestamp>,
}

pub async fn status(user_id: u64) -> laravel::Result<AiKeyStatus> {
    let existing = AiKey::first_where(AiKey::user_id.eq(user_id)).await?;
    Ok(AiKeyStatus {
        configured: existing.is_some(),
        last4: existing.as_ref().map(|key| key.last4.clone()),
        validated_at: existing.map(|key| key.validated_at),
    })
}

pub async fn save(user_id: u64, key: &str) -> laravel::Result<AiKey> {
    if !is_gemini_key_format(key) {
        return Err(laravel::Error::msg("A chave tem de ter o formato do Google AI Studio."));
    }

    validate_google_key(key)
        .await
        .map_err(|error| laravel::Error::msg(error.message()))?;

    store_validated(user_id, key).await
}

pub async fn store_validated(user_id: u64, key: &str) -> laravel::Result<AiKey> {
    let cipher = cipher_from_config()?;
    let encrypted = cipher.encrypt(key)?;
    let last4: String = key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();
    let validated_at = laravel::now().timestamp();
    let ciphertext = encrypted.ciphertext;
    let nonce = encrypted.nonce;
    let key_id = encrypted.key_id;

    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id as i64))
            .select(["id"])
            .lock_for_update()
            .first::<(i64,)>()
            .await?;

        let existing = AiKey::first_where(AiKey::user_id.eq(user_id)).await?;
        let saved = if let Some(mut saved) = existing {
            update!(saved {
                ciphertext: ciphertext.clone(),
                nonce: nonce.clone(),
                key_id: key_id.clone(),
                last4: last4.clone(),
                validated_at: validated_at,
            })
            .await?;
            saved
        } else {
            create!(AiKey {
                user_id: user_id,
                ciphertext: ciphertext.clone(),
                nonce: nonce.clone(),
                key_id: key_id.clone(),
                last4: last4.clone(),
                validated_at: validated_at,
            })
            .await?
        };
        Ok(saved)
    })
    .await
}

pub async fn remove(user_id: u64) -> laravel::Result<()> {
    if let Some(key) = AiKey::first_where(AiKey::user_id.eq(user_id)).await? {
        key.delete().await?;
    }
    Ok(())
}

pub async fn decrypt_for_user(user_id: u64) -> laravel::Result<Option<String>> {
    let Some(saved) = AiKey::first_where(AiKey::user_id.eq(user_id)).await? else {
        return Ok(None);
    };
    let cipher = cipher_from_config()?;
    if saved.key_id != cipher.current_key_id() {
        return Err(laravel::Error::msg(
            "A chave guardada pertence a uma versão de chave mestra diferente.",
        ));
    }
    Ok(Some(cipher.decrypt(&saved.nonce, &saved.ciphertext)?))
}

pub async fn user_assistant(user_id: u64) -> laravel::Result<crate::services::assistant::GeminiAssistant> {
    let Some(key) = decrypt_for_user(user_id).await? else {
        return Err(laravel::Error::msg(
            "Configura a tua chave de IA em Perfil → Chave de IA.",
        ));
    };
    Ok(crate::services::assistant::GeminiAssistant::new(key))
}
