use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::db::{self, col};
use laravel::mail;
use laravel::testing::prelude::*;

fn app_with_database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = app_with_database_sessions)]
async fn the_real_ip_reaches_the_session_behind_the_proxy(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.post("/login")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    let ip: Option<String> = db::table("sessions")
        .filter(col("user_id").eq(user.id as i64))
        .value("ip_address")
        .await?;
    assert_eq!(ip.as_deref(), Some("203.0.113.7"));

    Ok(())
}

#[laravel::test(app = app_with_database_sessions)]
async fn generated_urls_use_https_behind_the_proxy(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().student().create().await?;

    app.post("/forgot-password")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .header("x-forwarded-proto", "https")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(
        emails[0].mailable().url.starts_with("https://"),
        "reset link must use https: {}",
        emails[0].mailable().url
    );

    Ok(())
}
