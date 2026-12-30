use app::models::User;
use laravel::db::{self, col};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

async fn login(app: &Application, user: &User) -> TestResponse {
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
}

fn app_with_database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

async fn active_sessions(user_id: u64) -> laravel::Result<u64> {
    db::table("sessions")
        .filter(col("user_id").eq(user_id as i64) & col("revoked_at").is_null())
        .count()
        .await
}

#[laravel::test(app = app_with_database_sessions)]
async fn a_third_login_revokes_the_oldest_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    let first = login(&app, &user).await;
    let second = login(&app, &user).await;
    let third = login(&app, &user).await;

    assert_eq!(active_sessions(user.id).await?, 2);

    app.get("/login")
        .with_cookies_from(&second)
        .await
        .assert_redirect_to("/");
    app.get("/login")
        .with_cookies_from(&third)
        .await
        .assert_redirect_to("/");

    app.get("/")
        .with_cookies_from(&first)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("flash.sessionRevoked", true);

    Ok(())
}

#[laravel::test(app = app_with_database_sessions)]
async fn simultaneous_logins_never_leave_more_than_two_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let _existing = login(&app, &user).await;

    let (first, second) = tokio::join!(login(&app, &user), login(&app, &user));

    first.assert_redirect_to("/").assert_authenticated_as(&user);
    second.assert_redirect_to("/").assert_authenticated_as(&user);

    assert!(active_sessions(user.id).await? <= 2);

    Ok(())
}
