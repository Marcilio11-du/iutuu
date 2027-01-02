use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::{Role, User};

#[model]
pub struct Project {
    pub id: u64,
    pub title: String,
    pub cover_url: Option<String>,
    #[default]
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub links: HasMany<ProjectLink>,
}

#[model(table = "project_links")]
pub struct ProjectLink {
    pub id: u64,
    pub project_id: u64,
    pub label: String,
    pub url: String,
    pub icon: Option<String>,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _project: &Project) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _project: &Project) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _project: &Project) -> bool {
        user.role == Role::Admin
    }
}
