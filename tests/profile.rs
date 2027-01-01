use app::models::User;
use laravel::testing::prelude::*;

fn database_sessions_app() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test]
async fn guests_cannot_access_the_profile(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
    app.put("/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_see_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("profile/Show")
        .equals("user.name", user.name)
        .equals("user.email", user.email);

    Ok(())
}

#[laravel::test]
async fn users_can_update_name_and_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .form([
            ("name", "Nome Novo"),
            ("email", "Novo@Example.com"),
            ("current_password", "password"),
        ])
        .await
        .assert_redirect_to("/profile");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Nome Novo");
    assert_eq!(user.email, "novo@example.com");

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("name", "Outro"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/profile");

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.name, "Outro");
    assert_eq!(user.email, "novo@example.com");

    Ok(())
}

#[laravel::test]
async fn changing_the_email_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("email", "novo@example.com")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("email", "novo@example.com"), ("current_password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["current_password"])
        .assert_invalid_messages(&[("current_password", "The password is incorrect.")]);

    let unchanged = User::find_or_fail(user.id).await?;
    assert_eq!(unchanged.email, user.email);

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("email", "novo@example.com"), ("current_password", "password")])
        .await
        .assert_redirect_to("/profile");

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.email, "novo@example.com");

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password_with_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/profile")
        .assert_authenticated_as(&user);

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
async fn changing_the_password_requires_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("password", "new-password"), ("password_confirmation", "new-password")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"])
        .assert_invalid_messages(&[("current_password", "The password is incorrect.")]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn updating_the_email_rejects_another_accounts_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;
    let other = User::factory().student().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .form([("email", other.email.as_str())])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    let user = User::find_or_fail(user.id).await?;
    assert_ne!(user.email, other.email);

    Ok(())
}

#[laravel::test(app = database_sessions_app)]
async fn changing_the_password_revokes_the_other_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    let other_device = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    other_device.assert_redirect_to("/").assert_authenticated_as(&user);

    app.put("/profile")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/profile")
        .assert_authenticated_as(&user);

    app.get("/")
        .with_cookies_from(&other_device)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("flash.sessionRevoked", true);

    Ok(())
}
