use app::actions::settings;
use app::models::{Role, User};
use laravel::db::{self, col};
use laravel::testing::prelude::*;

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

fn form(email: &str) -> Vec<(&'static str, &str)> {
    vec![
        ("name", "Ana"),
        ("email", email),
        ("password", "password123"),
        ("password_confirmation", "password123"),
    ]
}

#[laravel::test]
async fn the_registration_page_is_not_found_when_the_key_is_off(app: Application) {
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn registration_refuses_when_the_key_is_off(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form(form("ana@example.com"))
        .await
        .assert_not_found()
        .assert_guest();

    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test]
async fn registration_creates_and_logs_in_when_the_key_is_on(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;

    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Register");

    app.post("/register")
        .form(form("Ana@Example.com"))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("the account was created");

    assert_eq!(user.name, "Ana");
    assert_eq!(user.role, Role::Student);
    assert!(user.active);
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn registration_validates_the_password(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ana"),
            ("email", "ana@example.com"),
            ("password", "password123"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ana"),
            ("email", "ana@example.com"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_duplicate_email(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;
    let existing = User::factory().student().create().await?;

    app.post("/register")
        .from("/register")
        .form(form(&existing.email))
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test(app = app_with_database_sessions)]
async fn registration_respects_the_session_limit(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;
    app.post("/register")
        .form(form("ana@example.com"))
        .await
        .assert_redirect_to("/");

    let user = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("the account was created");
    assert_eq!(active_sessions(user.id).await?, 1);

    for _ in 0..2 {
        app.post("/login")
            .form([("email", "ana@example.com"), ("password", "password123")])
            .await
            .assert_redirect_to("/");
    }

    assert_eq!(active_sessions(user.id).await?, 2);

    Ok(())
}

#[laravel::test]
async fn registration_is_rate_limited_per_client(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;

    for index in 0..5 {
        let email = format!("ana{index}@example.com");
        app.post("/register")
            .from("/register")
            .form([
                ("name", "Ana"),
                ("email", email.as_str()),
                ("password", "short"),
                ("password_confirmation", "short"),
            ])
            .await
            .assert_redirect_back_with_errors(&["password"]);
    }

    app.post("/register")
        .form(form("blocked@example.com"))
        .await
        .assert_status(429);

    app.assert_database_empty("users").await;

    Ok(())
}
