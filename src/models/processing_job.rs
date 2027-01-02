use laravel::Enum;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Lesson, Upload};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProcessingStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

#[model]
pub struct ProcessingJob {
    pub id: u64,
    pub lesson_id: u64,
    pub upload_id: u64,
    #[default]
    pub status: ProcessingStatus,
    #[default]
    pub attempts: i32,
    #[default]
    pub progress: i32,
    pub locked_at: Option<Timestamp>,
    pub lock_token: Option<String>,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
    #[belongs_to]
    pub upload: BelongsTo<Upload>,
}
