use app::actions::ai_keys::{KeyCipher, decrypt_for_user, is_gemini_key_format};
use app::models::{AiKey, User};
use laravel::http::client;
use laravel::testing::{TestResponse, prelude::*};

fn valid_key(suffix: &str) -> String {
    format!("AIza{}{}", "x".repeat(31), suffix)
}

async fn put_ai_key(app: &Application, user: &User, key: &str) -> TestResponse {
    app.put("/api/me/ai-key")
        .acting_as(user)
        .json(json!({ "api_key": key }))
        .await
}

#[laravel::test]
fn gemini_key_format_is_strict() {
    let key = valid_key("abcd");
    assert_eq!(key.len(), 39);
    assert!(is_gemini_key_format(&key));
    assert!(!is_gemini_key_format("AIza"));
    assert!(!is_gemini_key_format(&format!("AIzb{}", "x".repeat(35))));
    assert!(!is_gemini_key_format(&format!("AIza{}!", "x".repeat(34))));
    assert!(!is_gemini_key_format(&format!("AIza{}a", "x".repeat(35))));
}

#[laravel::test]
fn cipher_uses_a_fresh_nonce_and_authenticates_the_ciphertext(_app: Application) -> laravel::Result<()> {
    let cipher = KeyCipher::from_hex(&"22".repeat(32), "v1")?;
    let key = valid_key("abcd");

    let first = cipher.encrypt(&key)?;
    let second = cipher.encrypt(&key)?;

    assert_ne!(first.ciphertext, key);
    assert_ne!(first.ciphertext, second.ciphertext);
    assert_ne!(first.nonce, second.nonce);
    assert_eq!(first.key_id, "v1");
    assert_eq!(cipher.decrypt(&first.nonce, &first.ciphertext)?, key);
    assert_eq!(cipher.decrypt(&second.nonce, &second.ciphertext)?, key);

    let other = KeyCipher::from_hex(&"33".repeat(32), "v1")?;
    assert!(other.decrypt(&first.nonce, &first.ciphertext).is_err());

    let mut tampered = first.ciphertext.clone();
    tampered.push('0');
    assert!(cipher.decrypt(&first.nonce, &tampered).is_err());

    assert!(KeyCipher::from_hex("not-hex", "v1").is_err());
    assert!(KeyCipher::from_hex("é", "v1").is_err());
    assert!(KeyCipher::from_hex(&"22".repeat(31), "v1").is_err());

    Ok(())
}

#[laravel::test]
async fn guests_cannot_use_the_ai_key_api(app: Application) {
    app.get("/api/me/ai-key").await.assert_redirect_to("/login");
    app.put("/api/me/ai-key")
        .json(json!({ "api_key": valid_key("abcd") }))
        .await
        .assert_unauthorized();
    app.delete("/api/me/ai-key")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn profile_allows_clipboard_read(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    app.get("/profile")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_header("permissions-policy", "clipboard-read=(self)")
        .assert_see("name=\"csrf-token\"");

    Ok(())
}

#[laravel::test]
async fn students_validate_encrypt_replace_and_remove_their_ai_key(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let other = User::factory().student().create().await?;
    let key = valid_key("wxyz");
    let replacement = valid_key("1234");
    let key_for_callback = key.clone();
    let replacement_for_callback = replacement.clone();
    let http = client::fake().with(
        "generativelanguage.googleapis.com/*",
        move |request: &client::Request| {
            if request.has_header("x-goog-api-key", &key_for_callback)
                || request.has_header("x-goog-api-key", &replacement_for_callback)
            {
                200
            } else {
                401
            }
        },
    );

    app.get("/api/me/ai-key")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("configured", false)
        .assert_json_path("last4", serde_json::Value::Null);

    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": key }))
        .await
        .assert_ok()
        .assert_json_path("configured", true)
        .assert_json_path("last4", "wxyz");

    let saved = AiKey::first_where(AiKey::user_id.eq(student.id))
        .await?
        .expect("key was saved");
    assert_eq!(saved.last4, "wxyz");
    assert_eq!(saved.key_id, "v1");
    assert!(!saved.ciphertext.is_empty());
    assert!(!saved.nonce.is_empty());
    assert_ne!(saved.ciphertext, key);
    assert!(!saved.ciphertext.contains(&key));
    assert_eq!(decrypt_for_user(student.id).await?.as_deref(), Some(key.as_str()));

    app.get("/api/me/ai-key")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("configured", true)
        .assert_json_path("last4", "wxyz");

    app.get("/api/me/ai-key")
        .acting_as(&other)
        .await
        .assert_ok()
        .assert_json_path("configured", false)
        .assert_json_path("last4", serde_json::Value::Null);

    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": replacement }))
        .await
        .assert_ok()
        .assert_json_path("last4", "1234");

    assert_eq!(AiKey::query().filter(AiKey::user_id.eq(student.id)).count().await?, 1);
    assert_eq!(
        decrypt_for_user(student.id).await?.as_deref(),
        Some(replacement.as_str())
    );

    app.delete("/api/me/ai-key")
        .acting_as(&student)
        .await
        .assert_no_content();
    assert!(AiKey::first_where(AiKey::user_id.eq(student.id)).await?.is_none());

    app.get("/api/me/ai-key")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("configured", false);

    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test]
async fn invalid_format_is_rejected_without_contacting_google(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let http = client::fake();

    for invalid in ["", "AIza", "AIza123", &format!("AIza{}", "x".repeat(36))] {
        app.put("/api/me/ai-key")
            .acting_as(&student)
            .json(json!({ "api_key": invalid }))
            .await
            .assert_unprocessable();
    }

    http.assert_sent_count(0);
    assert!(AiKey::first_where(AiKey::user_id.eq(student.id)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn google_errors_are_distinguished_and_nothing_is_saved(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let key = valid_key("abcd");

    let _invalid = client::fake().with("generativelanguage.googleapis.com/*", 401);
    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": key }))
        .await
        .assert_unprocessable();
    assert!(AiKey::first_where(AiKey::user_id.eq(student.id)).await?.is_none());
    drop(_invalid);

    let _quota = client::fake().with("generativelanguage.googleapis.com/*", 429);
    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": key }))
        .await
        .assert_status(429);
    assert!(AiKey::first_where(AiKey::user_id.eq(student.id)).await?.is_none());
    drop(_quota);

    let _network = client::fake().with("generativelanguage.googleapis.com/*", client::failed_connection());
    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": key }))
        .await
        .assert_status(503);
    assert!(AiKey::first_where(AiKey::user_id.eq(student.id)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn putting_the_ai_key_is_rate_limited(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    for _ in 0..5 {
        app.put("/api/me/ai-key")
            .acting_as(&student)
            .json(json!({ "api_key": "invalida" }))
            .await
            .assert_unprocessable();
    }

    app.put("/api/me/ai-key")
        .acting_as(&student)
        .json(json!({ "api_key": "invalida" }))
        .await
        .assert_status(429);

    Ok(())
}

#[laravel::test]
async fn simultaneous_ai_key_saves_are_merged(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let _http = client::fake().with("generativelanguage.googleapis.com/*", 200);
    let first_key = valid_key("aaaa");
    let second_key = valid_key("bbbb");

    let (first, second) = tokio::join!(
        put_ai_key(&app, &student, &first_key),
        put_ai_key(&app, &student, &second_key)
    );

    first.assert_ok();
    second.assert_ok();
    assert_eq!(AiKey::query().filter(AiKey::user_id.eq(student.id)).count().await?, 1);
    let stored = decrypt_for_user(student.id).await?.expect("key was saved");
    assert!(stored == first_key || stored == second_key);

    Ok(())
}
