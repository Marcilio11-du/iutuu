use laravel::db::{self, col, values};
use laravel::errors::Status;
use laravel::hash::Password;
use laravel::model::create;
use laravel::now;

use crate::actions::settings;
use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountOrigin {
    Admin,
    Registration,
}

pub struct NewAccount {
    pub name: String,
    pub email: String,
    pub password: Password,
}

#[derive(Debug, thiserror::Error, Status)]
pub enum CreateAccountError {
    #[error("O registo está fechado")]
    #[status(404)]
    RegistrationClosed,
    #[error("Este email já está registado")]
    #[status(422)]
    EmailTaken,
}

pub async fn create_account(origin: AccountOrigin, account: NewAccount) -> laravel::Result<User> {
    if origin == AccountOrigin::Registration && !settings::registration_open().await? {
        return Err(CreateAccountError::RegistrationClosed.into());
    }

    let email = account.email.trim().to_lowercase();
    let user = match create!(User {
        name: account.name.trim(),
        email: &email,
        password: &account.password,
    })
    .await
    {
        Ok(user) => user,
        Err(error) if db::is_unique_violation(&error) => {
            return Err(CreateAccountError::EmailTaken.into());
        }
        Err(error) => return Err(error),
    };

    Ok(user)
}

pub async fn reactivate_account(user_id: u64) -> laravel::Result<()> {
    db::table("users")
        .filter(col("id").eq(user_id as i64))
        .update(values! {
            active: true,
            updated_at: now().timestamp(),
        })
        .await?;

    Ok(())
}

pub async fn deactivate_account(user_id: u64) -> laravel::Result<()> {
    let user_id = user_id as i64;
    let timestamp = now().timestamp();

    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id))
            .update(values! {
                active: false,
                updated_at: timestamp,
            })
            .await?;

        db::table("sessions")
            .filter(col("user_id").eq(user_id) & col("revoked_at").is_null())
            .update(values! {
                revoked_at: timestamp,
                payload: "{}",
            })
            .await?;

        Ok(())
    })
    .await
}
