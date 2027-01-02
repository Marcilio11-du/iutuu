use std::time::Duration;

use app::services::r2;
use laravel::config::filesystems::{DiskConfig, Filesystems};
use laravel::storage;
use laravel::testing::prelude::*;

fn r2_configured_app() -> Application {
    app::testing::configure()
        .with_env("R2_ACCOUNT_ID", "0123456789abcdef0123456789abcdef")
        .with_env("R2_ACCESS_KEY_ID", "access-key")
        .with_env("R2_SECRET_ACCESS_KEY", "secret-key")
        .with_env("R2_BUCKET", "iutuu-videos")
        .with_env("R2_PUBLIC_URL", "https://cdn.example.com")
        .create()
}

#[laravel::test(app = r2_configured_app)]
async fn r2_disk_is_registered_from_environment(app: Application) -> laravel::Result<()> {
    let filesystems = app.config().get::<Filesystems>().expect("filesystems config");
    let Some(DiskConfig::S3(disk)) = filesystems.disks.get("r2") else {
        panic!("the r2 disk must be an S3 disk");
    };

    assert_eq!(disk.bucket, "iutuu-videos");
    assert_eq!(disk.region, "auto");
    assert_eq!(
        disk.endpoint.as_deref(),
        Some("https://0123456789abcdef0123456789abcdef.r2.cloudflarestorage.com")
    );
    assert_eq!(disk.public_url.as_deref(), Some("https://cdn.example.com"));
    let credentials = disk.credentials.as_ref().expect("R2 credentials");
    assert_eq!(credentials.access_key, "access-key");
    assert_eq!(credentials.secret_key, "secret-key");

    Ok(())
}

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
