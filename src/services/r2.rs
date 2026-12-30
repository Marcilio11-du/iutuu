use std::time::Duration;

use laravel::storage::{self, SignedRequest};

pub async fn upload_url(key: &str, lifetime: Duration) -> laravel::Result<SignedRequest> {
    storage::disk("r2")?.temporary_upload_url(key, lifetime).await
}

pub async fn read_url(key: &str, lifetime: Duration) -> laravel::Result<String> {
    storage::disk("r2")?.temporary_url(key, lifetime).await
}
