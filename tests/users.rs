use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn factories_create_admins_and_students(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    assert_eq!(User::find_or_fail(admin.id).await?.role, Role::Admin);
    assert_eq!(User::find_or_fail(student.id).await?.role, Role::Student);

    Ok(())
}

#[laravel::test]
async fn users_are_active_by_default_and_can_be_deactivated(_app: Application) -> laravel::Result<()> {
    let active = User::factory().create().await?;
    let inactive = User::factory().create().active(false).await?;

    assert_eq!(active.role, Role::Student);
    assert!(User::find_or_fail(active.id).await?.active);
    assert!(!User::find_or_fail(inactive.id).await?.active);

    Ok(())
}
