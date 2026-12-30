use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "ai_keys")]
pub struct AiKey {
    pub id: u64,
    pub user_id: u64,
    pub ciphertext: String,
    pub nonce: String,
    pub key_id: String,
    pub last4: String,
    pub validated_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
