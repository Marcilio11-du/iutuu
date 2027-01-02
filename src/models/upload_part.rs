use laravel::model::{BelongsTo, model};

use crate::models::Upload;

#[model]
pub struct UploadPart {
    pub id: u64,
    pub upload_id: u64,
    pub part_number: i32,
    pub etag: String,
    #[belongs_to]
    pub upload: BelongsTo<Upload>,
}
