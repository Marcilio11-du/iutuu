use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Lesson, User};

#[model(table = "lesson_progresses")]
pub struct LessonProgress {
    pub id: u64,
    pub user_id: u64,
    pub lesson_id: u64,
    #[default]
    pub position_seconds: i64,
    #[default]
    pub completed: bool,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
}
