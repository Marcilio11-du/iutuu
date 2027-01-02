use std::time::Duration;

use laravel::db::{self, col, values};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Valid, invalid};

use crate::config::services::Worker;
use crate::models::{Lesson, ProcessingJob, ProcessingStatus, Upload};

pub async fn claim() -> laravel::Result<Json<serde_json::Value>> {
    let config = laravel::config();
    let worker = config.section::<Worker>();
    let timeout = worker.lock_timeout_seconds;
    let max_attempts = worker.max_attempts.max(1);
    let max_attempts_error = format!("O trabalho excedeu o número máximo de tentativas ({max_attempts}).");
    let current = laravel::now().timestamp();
    let cutoff = current
        .checked_sub(Duration::from_secs(timeout))
        .unwrap_or(Timestamp::MIN);

    let claimed = db::transaction(async |_| {
        db::table("processing_jobs")
            .filter(col("status").eq("running") & col("locked_at").lt(cutoff) & col("attempts").gt(max_attempts - 1))
            .update(values! {
                status: "failed",
                locked_at: None::<Timestamp>,
                lock_token: None::<String>,
                error: max_attempts_error.as_str(),
                updated_at: current,
            })
            .await?;

        db::table("processing_jobs")
            .filter(col("status").eq("running") & col("locked_at").lt(cutoff))
            .update(values! {
                status: "pending",
                locked_at: None::<Timestamp>,
                lock_token: None::<String>,
                updated_at: current,
            })
            .await?;

        let Some(mut job) = ProcessingJob::query()
            .filter(ProcessingJob::status.eq(ProcessingStatus::Pending))
            .order_by(ProcessingJob::id.asc())
            .lock_for_update()
            .skip_locked()
            .first()
            .await?
        else {
            return Ok(None);
        };

        let lock_token = laravel::str::random(40);
        let attempts = job.attempts + 1;
        update!(job {
            status: ProcessingStatus::Running,
            attempts: attempts,
            locked_at: Some(current),
            lock_token: Some(lock_token.clone()),
            error: None::<String>,
        })
        .await?;

        Ok(Some((job, lock_token)))
    })
    .await?;

    let Some((job, lock_token)) = claimed else {
        return Ok(Json(serde_json::json!({ "job": null })));
    };

    let upload = Upload::find_or_fail(job.upload_id).await?;

    Ok(Json(serde_json::json!({
        "job": {
            "id": job.id,
            "lesson_id": job.lesson_id,
            "upload_id": job.upload_id,
            "attempts": job.attempts,
            "progress": job.progress,
            "lock_token": lock_token,
            "object_key": upload.object_key,
            "filename": upload.filename,
        }
    })))
}

#[laravel::input]
#[validate(anyone)]
pub struct ProgressInput {
    #[validate(required, min_value(0), max_value(100))]
    pub progress: i32,
    #[validate(required)]
    pub lock_token: String,
}

pub async fn progress(
    mut job: ProcessingJob,
    Valid(form): Valid<ProgressInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    if job.status != ProcessingStatus::Running || job.lock_token.as_deref() != Some(form.lock_token.as_str()) {
        return Err(laravel::abort(409));
    }

    update!(job {
        progress: form.progress,
        locked_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(Json(serde_json::json!({
        "id": job.id,
        "status": "running",
        "progress": job.progress,
    })))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompleteInput {
    #[validate(required)]
    pub lock_token: String,
    #[validate(required, min_value(1), max_value(2147483647))]
    pub duration_seconds: i64,
    #[validate(required, max_length(255))]
    pub playlist_key: String,
    #[serde(default)]
    #[validate(max_length(255))]
    pub captions_key: Option<String>,
}

pub async fn complete(
    mut job: ProcessingJob,
    Valid(form): Valid<CompleteInput>,
) -> laravel::Result<Json<serde_json::Value>> {
    if job.status == ProcessingStatus::Completed {
        return Ok(Json(serde_json::json!({ "id": job.id, "status": "completed" })));
    }
    if job.status != ProcessingStatus::Running || job.lock_token.as_deref() != Some(form.lock_token.as_str()) {
        return Err(laravel::abort(409));
    }

    let playlist_key = form.playlist_key.trim().to_owned();
    if playlist_key.is_empty() {
        invalid!(playlist_key => "A chave da playlist é obrigatória.");
    }
    let captions_key = form
        .captions_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(str::to_owned);
    let duration_seconds = form.duration_seconds;
    let mut lesson = Lesson::find_or_fail(job.lesson_id).await?;

    db::transaction(async |_| {
        update!(job {
            status: ProcessingStatus::Completed,
            progress: 100,
            locked_at: None::<Timestamp>,
            lock_token: None::<String>,
            error: None::<String>,
        })
        .await?;

        let has_newer_job = ProcessingJob::query()
            .filter(ProcessingJob::lesson_id.eq(job.lesson_id) & ProcessingJob::id.gt(job.id))
            .exists()
            .await?;
        if !has_newer_job {
            update!(lesson {
                duration_seconds: duration_seconds,
                playlist_key: Some(playlist_key.clone()),
                captions_key: captions_key.clone(),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(serde_json::json!({ "id": job.id, "status": "completed" })))
}

#[laravel::input]
#[validate(anyone)]
pub struct FailInput {
    #[validate(required)]
    pub lock_token: String,
    pub error: Option<String>,
}

pub async fn fail(mut job: ProcessingJob, Valid(form): Valid<FailInput>) -> laravel::Result<Json<serde_json::Value>> {
    if job.status == ProcessingStatus::Failed {
        return Ok(Json(serde_json::json!({ "id": job.id, "status": "failed" })));
    }
    if job.status != ProcessingStatus::Running || job.lock_token.as_deref() != Some(form.lock_token.as_str()) {
        return Err(laravel::abort(409));
    }

    update!(job {
        status: ProcessingStatus::Failed,
        locked_at: None::<Timestamp>,
        lock_token: None::<String>,
        error: form.error,
    })
    .await?;

    Ok(Json(serde_json::json!({ "id": job.id, "status": "failed" })))
}
