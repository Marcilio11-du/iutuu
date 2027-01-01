use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

fn database_sessions_app() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

async fn request_reset_token(app: &Application, email: &str) -> String {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", email)])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "Se o email existir, enviámos instruções.");

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to(email));

    emails[0].mailable().token.clone()
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let token = request_reset_token(&app, &user.email).await;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_reset_token_only_works_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let token = request_reset_token(&app, &user.email).await;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/reset-password")
        .from("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "other-password"),
            ("password_confirmation", "other-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "This password reset token is invalid.")]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn a_reset_token_expires(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let token = request_reset_token(&app, &user.email).await;

    app.travel(61.minutes());

    app.post("/reset-password")
        .from("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "This password reset token is invalid.")]);

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_response_without_an_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "missing@example.com")])
        .await
        .assert_redirect_to("/forgot-password")
        .assert_session_has("status", "Se o email existir, enviámos instruções.");

    mail.assert_not_sent::<ResetPasswordEmail>();

    Ok(())
}

#[laravel::test]
async fn forgot_password_is_rate_limited_per_ip(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    for index in 0..5 {
        let email = format!("missing{index}@example.com");
        app.post("/forgot-password")
            .from("/forgot-password")
            .form([("email", email.as_str())])
            .await
            .assert_redirect_to("/forgot-password");
    }

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "sixth@example.com")])
        .await
        .assert_status(429);

    mail.assert_not_sent::<ResetPasswordEmail>();

    Ok(())
}

#[laravel::test]
async fn resetting_the_password_revokes_existing_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&user);

    let token = request_reset_token(&app, &user.email).await;
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.get("/")
        .with_cookies_from(&login)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("flash.sessionRevoked", true);

    Ok(())
}

#[laravel::test(app = database_sessions_app)]
async fn resetting_the_password_revokes_existing_database_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&user);

    let token = request_reset_token(&app, &user.email).await;
    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/login");

    app.get("/")
        .with_cookies_from(&login)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("flash.sessionRevoked", true);

    Ok(())
}
