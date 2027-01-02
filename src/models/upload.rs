use laravel::Enum;
use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Lesson, Role, UploadPart, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UploadStatus {
    Uploading,
    Completed,
    Aborted,
}

#[model]
pub struct Upload {
    pub id: u64,
    pub lesson_id: u64,
    pub object_key: String,
    pub multipart_upload_id: String,
    pub filename: String,
    pub parts_total: i32,
    #[default]
    pub status: UploadStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub lesson: BelongsTo<Lesson>,
    #[has_many]
    pub parts: HasMany<UploadPart>,
}

pub struct UploadPolicy;

#[policy]
impl UploadPolicy {
    pub fn view(user: &User, _upload: &Upload) -> bool {
        user.role == Role::Admin
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _upload: &Upload) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _upload: &Upload) -> bool {
        user.role == Role::Admin
    }
}
