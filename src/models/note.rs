use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Lesson, User};

#[model(table = "notes")]
pub struct Note {
    pub id: u64,
    pub user_id: u64,
    pub lesson_id: u64,
    #[default]
    pub second: i64,
    pub text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
}

pub struct NotePolicy;

#[policy]
impl NotePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, note: &Note) -> Access {
        if note.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, note: &Note) -> Access {
        Self::view(user, note)
    }

    pub fn delete(user: &User, note: &Note) -> Access {
        Self::view(user, note)
    }
}
