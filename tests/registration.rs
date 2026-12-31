use app::actions::settings;
use app::models::{Role, User};
use laravel::testing::prelude::*;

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
