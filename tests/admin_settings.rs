use app::actions::settings;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_settings(app: Application) {
    app.get("/settings").await.assert_redirect_to("/login");
    app.put("/settings")
        .form([("registration_open", "1"), ("confirmation", "registo")])
        .await
        .assert_redirect_to("/login");

    assert!(!settings::registration_open().await.unwrap());
}

#[laravel::test]
async fn students_cannot_manage_settings(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    app.get("/settings").acting_as(&student).await.assert_forbidden();
    app.put("/settings")
        .acting_as(&student)
        .form([("registration_open", "1"), ("confirmation", "registo")])
        .await
        .assert_forbidden();

    assert!(!settings::registration_open().await?);

    Ok(())
}

#[laravel::test]
async fn admins_can_toggle_the_registration_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Show")
        .equals("registrationOpen", false);

    app.put("/settings")
        .acting_as(&admin)
        .form([("registration_open", "1"), ("confirmation", "registo")])
        .await
        .assert_redirect_to("/settings");
    assert!(settings::registration_open().await?);

    app.put("/settings")
        .acting_as(&admin)
        .form([("registration_open", "0"), ("confirmation", "registo")])
        .await
        .assert_redirect_to("/settings");
    assert!(!settings::registration_open().await?);

    Ok(())
}

#[laravel::test]
async fn changing_the_key_requires_confirmation(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings")
        .acting_as(&admin)
        .from("/settings")
        .form([("registration_open", "1")])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    assert!(!settings::registration_open().await?);

    app.put("/settings")
        .acting_as(&admin)
        .from("/settings")
        .form([("registration_open", "1"), ("confirmation", "outra")])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    assert!(!settings::registration_open().await?);

    settings::set_registration_open(true).await?;
    app.put("/settings")
        .acting_as(&admin)
        .from("/settings")
        .form([("registration_open", "0")])
        .await
        .assert_redirect_back_with_errors(&["confirmation"]);
    assert!(settings::registration_open().await?);

    Ok(())
}
