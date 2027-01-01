use std::time::Duration;

use app::actions::accounts::deactivate_account;
use app::actions::sessions::{SessionError, enforce_limit};
use app::models::User;
use laravel::db::{self, col, values};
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

#[laravel::test(app = app_with_database_sessions)]
async fn expired_sessions_do_not_count_towards_the_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let now = laravel::now().timestamp();
    let lifetime: Duration = *laravel::config().session.lifetime;
    let expired_at = now
        .checked_sub(lifetime + Duration::from_secs(60))
        .expect("timestamp within range");
    let active_created_at = expired_at
        .checked_sub(Duration::from_secs(3600))
        .expect("timestamp within range");

    // The live session was created before the expired one, so counting the expired
    // row towards the limit would evict the live session instead.
    db::table("sessions")
        .insert(values! {
            id: "live-session",
            user_id: user.id as i64,
            payload: "{}",
            last_activity: now,
            created_at: active_created_at,
        })
        .await?;
    db::table("sessions")
        .insert(values! {
            id: "expired-session",
            user_id: user.id as i64,
            payload: "{}",
            last_activity: expired_at,
            created_at: expired_at,
        })
        .await?;

    login(&app, &user).await.assert_redirect_to("/");

    let evicted = db::table("sessions")
        .filter(col("id").eq("live-session") & col("revoked_at").is_not_null())
        .exists()
        .await?;
    assert!(!evicted, "an expired session must not count towards the limit");

    Ok(())
}

#[laravel::test(app = app_with_database_sessions)]
async fn deactivated_accounts_cannot_start_a_session(_app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    deactivate_account(user.id).await?;

    let error = enforce_limit(user.id, "new-session-id").await.unwrap_err();

    assert!(matches!(
        error.downcast_ref::<SessionError>(),
        Some(SessionError::AccountInactive)
    ));
    assert_eq!(active_sessions(user.id).await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_database_sessions)]
async fn logging_in_again_from_the_same_session_does_not_revoke_it(_app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    enforce_limit(user.id, "other-browser-session").await?;
    enforce_limit(user.id, "same-browser-session").await?;
    enforce_limit(user.id, "same-browser-session").await?;

    assert_eq!(active_sessions(user.id).await?, 2);

    for session_id in ["other-browser-session", "same-browser-session"] {
        let revoked = db::table("sessions")
            .filter(col("id").eq(session_id) & col("revoked_at").is_not_null())
            .exists()
            .await?;
        assert!(!revoked, "logging in again with the same session must not revoke it");
    }

    Ok(())
}
