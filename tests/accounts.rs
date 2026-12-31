use app::actions::accounts::{AccountOrigin, CreateAccountError, NewAccount, create_account};
use app::actions::settings;
use app::models::{Role, User};
use laravel::testing::prelude::*;

fn account(name: &str, email: &str) -> NewAccount {
    NewAccount {
        name: name.to_owned(),
        email: email.to_owned(),
        password: "password".into(),
    }
}

#[laravel::test]
async fn registration_is_closed_by_default(app: Application) -> laravel::Result<()> {
    assert!(!settings::registration_open().await?);

    let error = create_account(AccountOrigin::Registration, account("Ana", "Ana@Example.com"))
        .await
        .unwrap_err();

    assert!(matches!(
        error.downcast_ref::<CreateAccountError>(),
        Some(CreateAccountError::RegistrationClosed)
    ));
    assert_eq!(error.status(), StatusCode::NOT_FOUND);
    app.assert_database_empty("users").await;

    Ok(())
}

#[laravel::test]
async fn admins_can_create_accounts_while_registration_is_closed(app: Application) -> laravel::Result<()> {
    let user = create_account(AccountOrigin::Admin, account("Bruno", "Bruno@Example.com")).await?;

    assert_eq!(user.role, Role::Student);
    assert!(user.active);
    assert_eq!(user.email, "bruno@example.com");

    let stored = User::find_or_fail(user.id).await?;
    assert_eq!(stored.email, "bruno@example.com");

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn registration_creates_accounts_when_the_key_is_on(_app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;
    assert!(settings::registration_open().await?);

    let user = create_account(AccountOrigin::Registration, account("Carla", "carla@example.com")).await?;

    assert_eq!(user.role, Role::Student);
    assert!(user.active);

    Ok(())
}

#[laravel::test]
async fn duplicate_emails_are_rejected_for_every_origin(app: Application) -> laravel::Result<()> {
    settings::set_registration_open(true).await?;
    create_account(AccountOrigin::Registration, account("Ana", "Ana@Example.com")).await?;

    for origin in [AccountOrigin::Registration, AccountOrigin::Admin] {
        let error = create_account(origin, account("Outra", " ana@example.com "))
            .await
            .unwrap_err();

        assert!(matches!(
            error.downcast_ref::<CreateAccountError>(),
            Some(CreateAccountError::EmailTaken)
        ));
        assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    app.assert_database_count("users", 1).await;

    Ok(())
}
