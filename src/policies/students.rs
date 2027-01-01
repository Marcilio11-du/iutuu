use laravel::auth::policy;

use crate::models::{Role, User};

pub struct StudentPolicy;

#[policy]
impl StudentPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, student: &User) -> bool {
        user.role == Role::Admin && student.role == Role::Student
    }

    pub fn delete(user: &User, student: &User) -> bool {
        user.role == Role::Admin && student.role == Role::Student
    }

    pub fn reactivate(user: &User, student: &User) -> bool {
        user.role == Role::Admin && student.role == Role::Student
    }
}
