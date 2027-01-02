use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart};
use laravel::storage::{self, SignedRequest};

use crate::config::services::R2;

pub async fn upload_url(key: &str, lifetime: Duration) -> laravel::Result<SignedRequest> {
    storage::disk("r2")?.temporary_upload_url(key, lifetime).await
}

pub async fn read_url(key: &str, lifetime: Duration) -> laravel::Result<String> {
    storage::disk("r2")?.temporary_url(key, lifetime).await
}

pub struct R2Multipart {
    inner: Inner,
}

enum Inner {
    Real { client: Client, bucket: String },
    Fake(Mutex<FakeState>),
}

#[derive(Default)]
struct FakeState {
    next_id: u64,
    uploads: HashMap<String, FakeUpload>,
    completed: HashSet<String>,
}

struct FakeUpload {
    key: String,
}

fn r2_error(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(format!("R2: {error}"))
}

impl R2Multipart {
    pub fn from_config(config: &R2) -> laravel::Result<Self> {
        let account = config
            .account_id
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("R2_ACCOUNT_ID isn't set"))?;
        let access_key = config
            .access_key_id
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("R2_ACCESS_KEY_ID isn't set"))?;
        let secret_key = config
            .secret_access_key
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("R2_SECRET_ACCESS_KEY isn't set"))?;
        let bucket = config
            .bucket
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| laravel::Error::msg("R2_BUCKET isn't set"))?;

        let credentials = Credentials::new(access_key, secret_key, None, None, "r2");
        let config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("auto"))
            .endpoint_url(format!("https://{account}.r2.cloudflarestorage.com"))
            .force_path_style(true)
            .credentials_provider(credentials)
            .build();

        Ok(Self {
            inner: Inner::Real {
                client: Client::from_conf(config),
                bucket: bucket.to_owned(),
            },
        })
    }

    pub fn fake() -> Self {
        Self {
            inner: Inner::Fake(Mutex::new(FakeState::default())),
        }
    }

    pub async fn start(&self, key: &str) -> laravel::Result<String> {
        match &self.inner {
            Inner::Real { client, bucket } => {
                let output = client
                    .create_multipart_upload()
                    .bucket(bucket)
                    .key(key)
                    .send()
                    .await
                    .map_err(r2_error)?;
                output
                    .upload_id()
                    .map(ToOwned::to_owned)
                    .ok_or_else(|| r2_error("create_multipart_upload didn't return an upload ID"))
            }
            Inner::Fake(state) => {
                let mut state = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                state.next_id += 1;
                let id = format!("fake-{}", state.next_id);
                state.uploads.insert(id.clone(), FakeUpload { key: key.to_owned() });
                Ok(id)
            }
        }
    }

    pub async fn part_url(
        &self,
        key: &str,
        upload_id: &str,
        part_number: u32,
        lifetime: Duration,
    ) -> laravel::Result<String> {
        match &self.inner {
            Inner::Real { client, bucket } => {
                let presigning = PresigningConfig::expires_in(lifetime).map_err(r2_error)?;
                let request = client
                    .upload_part()
                    .bucket(bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .part_number(part_number as i32)
                    .presigned(presigning)
                    .await
                    .map_err(r2_error)?;
                Ok(request.uri().to_owned())
            }
            Inner::Fake(state) => {
                let state = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let upload = state
                    .uploads
                    .get(upload_id)
                    .ok_or_else(|| r2_error("unknown multipart upload"))?;
                if upload.key != key {
                    return Err(r2_error("multipart upload key mismatch"));
                }
                Ok(format!(
                    "https://r2.fake/{key}?uploadId={upload_id}&partNumber={part_number}&expires={}",
                    lifetime.as_secs()
                ))
            }
        }
    }

    pub async fn complete(&self, key: &str, upload_id: &str, parts: &[(u32, String)]) -> laravel::Result<()> {
        match &self.inner {
            Inner::Real { client, bucket } => {
                let completed = parts
                    .iter()
                    .map(|(part_number, etag)| {
                        CompletedPart::builder()
                            .part_number(*part_number as i32)
                            .e_tag(etag)
                            .build()
                    })
                    .collect::<Vec<_>>();
                let result = client
                    .complete_multipart_upload()
                    .bucket(bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .multipart_upload(CompletedMultipartUpload::builder().set_parts(Some(completed)).build())
                    .send()
                    .await;

                match result {
                    Ok(_) => Ok(()),
                    Err(error) => {
                        if client.head_object().bucket(bucket).key(key).send().await.is_ok() {
                            Ok(())
                        } else {
                            Err(r2_error(error))
                        }
                    }
                }
            }
            Inner::Fake(state) => {
                let mut state = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(upload) = state.uploads.get(upload_id)
                    && upload.key != key
                {
                    return Err(r2_error("multipart upload key mismatch"));
                }
                if state.uploads.remove(upload_id).is_some() {
                    state.completed.insert(key.to_owned());
                    return Ok(());
                }
                if state.completed.contains(key) {
                    return Ok(());
                }
                Err(r2_error("unknown multipart upload"))
            }
        }
    }

    pub async fn abort(&self, key: &str, upload_id: &str) -> laravel::Result<()> {
        match &self.inner {
            Inner::Real { client, bucket } => {
                client
                    .abort_multipart_upload()
                    .bucket(bucket)
                    .key(key)
                    .upload_id(upload_id)
                    .send()
                    .await
                    .map_err(r2_error)?;
                Ok(())
            }
            Inner::Fake(state) => {
                let mut state = state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(upload) = state.uploads.remove(upload_id)
                    && upload.key != key
                {
                    return Err(r2_error("multipart upload key mismatch"));
                }
                Ok(())
            }
        }
    }
}
