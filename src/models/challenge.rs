use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Course, Role, User};

#[model(table = "challenges")]
pub struct Challenge {
    pub id: u64,
    pub course_id: u64,
    pub module_id: Option<u64>,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub course: BelongsTo<Course>,
}

#[model(table = "challenge_attachments")]
pub struct ChallengeAttachment {
    pub id: u64,
    pub challenge_id: u64,
    pub label: String,
    pub url: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub challenge: BelongsTo<Challenge>,
}

#[model(table = "challenge_completions")]
pub struct ChallengeCompletion {
    pub id: u64,
    pub user_id: u64,
    pub challenge_id: u64,
    pub completed_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub challenge: BelongsTo<Challenge>,
}

pub struct ChallengePolicy;

#[policy]
impl ChallengePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _challenge: &Challenge) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _challenge: &Challenge) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _challenge: &Challenge) -> bool {
        user.role == Role::Admin
    }
}
