use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_is_rendered(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("registrationOpen", false);
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().student().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_do_not_reveal_whether_the_email_exists(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Email ou palavra-passe incorrectos")])
        .assert_guest();

    app.post("/login")
        .from("/login")
        .form([("email", "missing@example.com"), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Email ou palavra-passe incorrectos")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn inactive_accounts_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().active(false).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Esta conta está desactivada. Fala com o administrador.")])
        .assert_guest();

    Ok(())
}
