use laravel::prelude::*;

use crate::actions::accounts::reactivate_account;
use crate::models::User;
use crate::policies::StudentPolicy;

pub async fn store(Authenticated(admin): Authenticated<User>, student: User) -> laravel::Result<Redirect> {
    admin.authorize(StudentPolicy::reactivate, &student).await?;

    reactivate_account(student.id).await?;

    Ok(Redirect::to("/students"))
}
