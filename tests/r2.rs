use std::time::Duration;

use app::services::r2;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn r2_generates_signed_upload_and_read_urls(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("r2")?;

    let upload = r2::upload_url("videos/1.mp4", Duration::from_secs(600)).await?;
    assert_eq!(upload.method.as_str(), "PUT");
    assert!(upload.url.contains("expires="));
    assert!(upload.url.contains("operation=upload"));

    let read = r2::read_url("videos/1.mp4", Duration::from_secs(300)).await?;
    assert!(read.contains("expires="));
    assert!(read.contains("operation=download"));
    assert_ne!(upload.url, read);

    Ok(())
}
