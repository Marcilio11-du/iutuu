use app::services::assistant::{Answer, Assistant, FakeAssistant, GeminiAssistant, GeminiConfig, Reference};
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn fake_assistant_returns_the_answer_and_records_the_question(_app: Application) -> laravel::Result<()> {
    let fake = FakeAssistant::with_answer(Answer {
        answer: "A aula explica isto aos 10 segundos.".to_owned(),
        references: vec![Reference {
            second: 10,
            label: "aos 00:10".to_owned(),
        }],
    });

    let answer = fake.ask("Aula: introdução", "O que é isto?").await?;

    assert_eq!(answer.answer, "A aula explica isto aos 10 segundos.");
    assert_eq!(answer.references[0].second, 10);
    assert_eq!(
        fake.calls(),
        vec![("Aula: introdução".to_owned(), "O que é isto?".to_owned())]
    );

    Ok(())
}

#[laravel::test]
async fn gemini_assistant_requires_an_api_key(_app: Application) -> laravel::Result<()> {
    let error = GeminiAssistant::from_config(&GeminiConfig {
        api_key: None,
        model: String::new(),
    })
    .err()
    .expect("missing API key must fail");

    assert!(error.to_string().contains("GEMINI_API_KEY"));

    Ok(())
}

#[laravel::test]
async fn gemini_assistant_parses_a_faked_response(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "generativelanguage.googleapis.com/*",
        |request: &client::Request| {
            if request.has_header("x-goog-api-key", "test-key") {
                json!({
                    "candidates": [{
                        "content": {
                            "parts": [{
                                "text": "{\"answer\":\"Resposta do Gemini\",\"references\":[{\"second\":5,\"label\":\"aos 00:05\"}]}"
                            }]
                        }
                    }]
                })
            } else {
                json!({ "error": "missing key" })
            }
        },
    );

    let assistant = GeminiAssistant::from_config(&GeminiConfig {
        api_key: Some("test-key".to_owned()),
        model: String::new(),
    })?;
    let answer = assistant.ask("Contexto da aula", "Pergunta?").await?;

    assert_eq!(answer.answer, "Resposta do Gemini");
    assert_eq!(answer.references[0].second, 5);
    http.assert_sent_count(1);

    Ok(())
}
