use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Course, User};

#[model(table = "ratings")]
pub struct Rating {
    pub id: u64,
    pub user_id: u64,
    pub course_id: u64,
    pub score: i32,
    #[default]
    pub comment: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub course: BelongsTo<Course>,
}
