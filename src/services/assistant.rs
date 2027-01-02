use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use laravel::config::Section;
use laravel::http::client;
use serde::{Deserialize, Serialize};
use serde_json::json;

const DEFAULT_MODEL: &str = "gemini-3.5-flash-lite";
const GEMINI_ENDPOINT: &str = "https://generativelanguage.googleapis.com/v1beta/models";

#[derive(Clone, Debug, Section)]
pub struct GeminiConfig {
    #[env("GEMINI_API_KEY")]
    pub api_key: Option<String>,
    #[env("GEMINI_MODEL", default = "gemini-3.5-flash-lite")]
    pub model: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    pub second: u32,
    pub label: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub answer: String,
    #[serde(default)]
    pub references: Vec<Reference>,
}

#[async_trait]
pub trait Assistant: Send + Sync {
    async fn ask(&self, context: &str, question: &str) -> laravel::Result<Answer>;
}

pub fn from_config() -> laravel::Result<Arc<dyn Assistant>> {
    let app = laravel::config();
    let config = app.section::<GeminiConfig>();
    Ok(Arc::new(GeminiAssistant::from_config(config)?))
}

pub struct GeminiAssistant {
    api_key: String,
    model: String,
}

impl GeminiAssistant {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: DEFAULT_MODEL.to_owned(),
        }
    }

    pub fn with_model(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
        }
    }

    pub fn from_config(config: &GeminiConfig) -> laravel::Result<Self> {
        let api_key = config
            .api_key
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("GEMINI_API_KEY isn't set"))?;
        let model = config.model.trim();
        let model = if model.is_empty() { DEFAULT_MODEL } else { model };

        Ok(Self::with_model(api_key, model))
    }
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<GeminiCandidate>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiContent,
}

#[derive(Deserialize)]
struct GeminiContent {
    parts: Vec<GeminiPart>,
}

#[derive(Deserialize)]
struct GeminiPart {
    text: Option<String>,
}

#[async_trait]
impl Assistant for GeminiAssistant {
    async fn ask(&self, context: &str, question: &str) -> laravel::Result<Answer> {
        let prompt = format!(
            "És o assistente de uma aula em vídeo. Responde em português europeu, com base apenas no contexto.\n\
             Contexto (linha do tempo da aula):\n{context}\n\n\
             Pergunta do aluno: {question}\n\n\
             Responde em JSON com o formato \
             {{\"answer\": \"...\", \"references\": [{{\"second\": 0, \"label\": \"...\"}}]}}. \
             Inclui em references os segundos da aula que suportam a resposta; usa uma lista vazia se não houver."
        );
        let body = json!({
            "contents": [{
                "role": "user",
                "parts": [{ "text": prompt }],
            }],
            "generationConfig": {
                "responseMimeType": "application/json",
                "temperature": 0.2,
            },
        });

        let response = client::post(format!("{GEMINI_ENDPOINT}/{}:generateContent", self.model))
            .header("x-goog-api-key", &self.api_key)
            .accept_json()
            .json(body)
            .timeout(Duration::from_secs(30))
            .ensure_successful()
            .await?;

        let payload: GeminiResponse = response.json()?;
        let text = payload
            .candidates
            .first()
            .and_then(|candidate| candidate.content.parts.first())
            .and_then(|part| part.text.as_deref())
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| laravel::Error::msg("o Gemini não devolveu resposta"))?;

        serde_json::from_str::<Answer>(text)
            .map_err(|error| laravel::Error::msg(format!("resposta inválida do Gemini: {error}")))
    }
}

pub struct FakeAssistant {
    answer: Answer,
    calls: Mutex<Vec<(String, String)>>,
}

impl FakeAssistant {
    pub fn new(answer: impl Into<String>) -> Self {
        Self {
            answer: Answer {
                answer: answer.into(),
                references: Vec::new(),
            },
            calls: Mutex::new(Vec::new()),
        }
    }

    pub fn with_answer(answer: Answer) -> Self {
        Self {
            answer,
            calls: Mutex::new(Vec::new()),
        }
    }

    pub fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap().clone()
    }
}

impl Default for FakeAssistant {
    fn default() -> Self {
        Self::new("Resposta de teste")
    }
}

#[async_trait]
impl Assistant for FakeAssistant {
    async fn ask(&self, context: &str, question: &str) -> laravel::Result<Answer> {
        self.calls
            .lock()
            .unwrap()
            .push((context.to_owned(), question.to_owned()));

        Ok(self.answer.clone())
    }
}
