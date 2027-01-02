use std::collections::HashSet;
use std::time::Duration;

use laravel::auth::Authenticated;
use laravel::container::Inject;
use laravel::db::{self, values};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use serde::Serialize;

use crate::models::{Lesson, ProcessingJob, ProcessingStatus, Upload, UploadPart, UploadPolicy, UploadStatus, User};
use crate::services::r2::R2Multipart;

const PART_URL_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PartResponse {
    part_number: i32,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    id: u64,
    status: UploadStatus,
    parts_total: i32,
    parts_done: usize,
    missing_parts: Vec<PartResponse>,
}

async fn response_for(upload: &Upload, r2: &R2Multipart) -> laravel::Result<UploadResponse> {
    let parts = UploadPart::query()
        .filter(UploadPart::upload_id.eq(upload.id))
        .order_by(UploadPart::part_number.asc())
        .get()
        .await?;
    let done: HashSet<i32> = parts.iter().map(|part| part.part_number).collect();

    let mut missing_parts = Vec::new();
    if upload.status == UploadStatus::Uploading {
        for part_number in 1..=upload.parts_total {
            if !done.contains(&part_number) {
                let url = r2
                    .part_url(
                        &upload.object_key,
                        &upload.multipart_upload_id,
                        part_number as u32,
                        PART_URL_TTL,
                    )
                    .await?;
                missing_parts.push(PartResponse { part_number, url });
            }
        }
    }

    Ok(UploadResponse {
        id: upload.id,
        status: upload.status,
        parts_total: upload.parts_total,
        parts_done: parts.len(),
        missing_parts,
    })
}

#[laravel::input]
#[validate(authorize(UploadPolicy::create))]
pub struct NewUpload {
    #[validate(required, max_length(200))]
    pub filename: String,
    #[validate(required, min_value(1), max_value(10000))]
    pub parts_total: i32,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    r2: Inject<R2Multipart>,
    Valid(form): Valid<NewUpload>,
) -> laravel::Result<Json<UploadResponse>> {
    user.authorize(UploadPolicy::create, ()).await?;

    let filename = form.filename.trim();
    if filename.is_empty()
        || filename == "."
        || filename == ".."
        || filename.contains(['/', '\\'])
        || filename.chars().any(char::is_control)
    {
        invalid!(filename => "O nome do ficheiro não é válido.");
    }
    let object_key = format!("videos/lessons/{}/{}/{}", lesson.id, laravel::str::uuid(), filename);
    let multipart_upload_id = r2.start(&object_key).await?;

    let upload = create!(Upload {
        lesson: &lesson,
        object_key,
        multipart_upload_id,
        filename,
        parts_total: form.parts_total,
        status: UploadStatus::Uploading,
    })
    .await?;

    Ok(Json(response_for(&upload, &r2).await?))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    r2: Inject<R2Multipart>,
    upload: Upload,
) -> laravel::Result<Json<UploadResponse>> {
    user.authorize(UploadPolicy::view, &upload).await?;

    Ok(Json(response_for(&upload, &r2).await?))
}

#[laravel::input]
#[validate(authorize(UploadPolicy::update, route("upload")))]
pub struct UpdateUpload {
    pub part_number: Option<i32>,
    #[validate(max_length(255))]
    pub etag: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    r2: Inject<R2Multipart>,
    upload: Upload,
    Valid(form): Valid<UpdateUpload>,
) -> laravel::Result<Json<UploadResponse>> {
    user.authorize(UploadPolicy::update, &upload).await?;

    if upload.status == UploadStatus::Uploading
        && let Some(part_number) = form.part_number
    {
        let Some(etag) = form.etag.as_deref().map(str::trim).filter(|etag| !etag.is_empty()) else {
            invalid!(etag => "O ETag da parte é obrigatório.");
        };
        if !(1..=upload.parts_total).contains(&part_number) {
            invalid!(part_number => "O número da parte está fora do intervalo.");
        }

        let upload_id = upload.id;
        db::transaction(async |_| {
            let mut upload = Upload::query()
                .filter(Upload::id.eq(upload_id))
                .lock_for_update()
                .first_or_fail()
                .await?;

            if upload.status != UploadStatus::Uploading {
                return Ok(());
            }

            db::table("upload_parts")
                .upsert(
                    values! {
                        upload_id: upload.id,
                        part_number: part_number,
                        etag: etag,
                    },
                    ["upload_id", "part_number"],
                    ["etag"],
                )
                .await?;

            let parts = UploadPart::query()
                .filter(UploadPart::upload_id.eq(upload.id))
                .order_by(UploadPart::part_number.asc())
                .get()
                .await?;

            if parts.len() as i32 == upload.parts_total {
                let etags: Vec<(u32, String)> = parts
                    .iter()
                    .map(|part| (part.part_number as u32, part.etag.clone()))
                    .collect();
                r2.complete(&upload.object_key, &upload.multipart_upload_id, &etags)
                    .await?;

                update!(upload {
                    status: UploadStatus::Completed
                })
                .await?;

                let mut lesson = Lesson::find_or_fail(upload.lesson_id).await?;
                update!(lesson {
                    video_key: Some(upload.object_key.clone())
                })
                .await?;
                create!(ProcessingJob {
                    lesson: &lesson,
                    upload: &upload,
                    status: ProcessingStatus::Pending,
                })
                .await?;
            }

            Ok(())
        })
        .await?;
    }

    let upload = Upload::find_or_fail(upload.id).await?;

    Ok(Json(response_for(&upload, &r2).await?))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    r2: Inject<R2Multipart>,
    upload: Upload,
) -> laravel::Result<Json<serde_json::Value>> {
    user.authorize(UploadPolicy::delete, &upload).await?;

    if upload.status == UploadStatus::Completed {
        laravel::abort!(409, "Um envio concluído não pode ser eliminado.");
    }

    if upload.status == UploadStatus::Uploading {
        r2.abort(&upload.object_key, &upload.multipart_upload_id).await?;
    }

    upload.delete().await?;

    Ok(Json(serde_json::json!({ "ok": true })))
}
