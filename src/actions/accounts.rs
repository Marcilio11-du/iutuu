use laravel::db;
use laravel::errors::Status;
use laravel::hash::Password;
use laravel::model::create;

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
