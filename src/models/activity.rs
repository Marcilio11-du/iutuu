use laravel::model::{BelongsTo, model};
use laravel::time::{Timestamp, civil::Date};

use crate::models::User;

#[model(table = "activities")]
pub struct Activity {
    pub id: u64,
    pub user_id: u64,
    pub date: Date,
    #[default]
    pub seconds: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
