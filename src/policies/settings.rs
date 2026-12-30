use laravel::auth::policy;

use crate::models::{Role, User};

pub struct SettingsPolicy;

#[policy]
impl SettingsPolicy {
    pub fn view(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User) -> bool {
        user.role == Role::Admin
    }
}
