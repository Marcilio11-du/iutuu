use app::models::{Course, Lesson, Module, ProcessingJob, ProcessingStatus, Upload, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_with_worker() -> Application {
    app::testing::configure()
        .with_env("WORKER_TOKEN", "worker-secret")
        .create()
}

fn app_with_two_worker_attempts() -> Application {
    app::testing::configure()
        .with_env("WORKER_TOKEN", "worker-secret")
        .with_env("WORKER_MAX_ATTEMPTS", "2")
        .create()
}

async fn create_job(filename: &str) -> laravel::Result<(ProcessingJob, Upload)> {
    let course = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula",
        published: true,
    })
    .await?;
    let upload = create!(Upload {
        lesson: &lesson,
        object_key: format!("videos/lessons/{}/{filename}", lesson.id),
        multipart_upload_id: "multipart-1",
        filename: filename,
        parts_total: 1,
    })
    .await?;
    let job = create!(ProcessingJob {
        lesson: &lesson,
        upload: &upload,
    })
    .await?;
    Ok((job, upload))
}

#[laravel::test(app = app_with_worker)]
async fn requests_without_the_worker_token_are_refused(app: Application) -> laravel::Result<()> {
    let (job, _upload) = create_job("video.mp4").await?;

    app.post("/api/worker/jobs/claim").await.assert_unauthorized();
    app.post("/api/worker/jobs/claim")
        .token("wrong-token")
        .await
        .assert_unauthorized();
    app.post(format!("/api/worker/jobs/{}/complete", job.id))
        .json(json!({ "lock_token": "anything" }))
        .await
        .assert_unauthorized();
    app.post(format!("/api/worker/jobs/{}/progress", job.id))
        .token("wrong-token")
        .json(json!({ "progress": 50, "lock_token": "anything" }))
        .await
        .assert_unauthorized();
    app.post(format!("/api/worker/jobs/{}/fail", job.id))
        .token("wrong-token")
        .json(json!({ "lock_token": "anything", "error": "boom" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = app_with_worker)]
async fn worker_claims_one_job_at_a_time_and_completes_it(app: Application) -> laravel::Result<()> {
    let (first, _first_upload) = create_job("first.mp4").await?;
    let (second, _second_upload) = create_job("second.mp4").await?;

    let claimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed.assert_ok();
    let body = claimed.json();
    assert_eq!(body["job"]["id"].as_u64(), Some(first.id));
    assert_eq!(body["job"]["lesson_id"].as_u64(), Some(first.lesson_id));
    assert_eq!(body["job"]["upload_id"].as_u64(), Some(first.upload_id));
    assert_eq!(body["job"]["attempts"], 1);
    let lock_token = body["job"]["lock_token"].as_str().expect("lock token").to_owned();

    let claimed_again = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed_again.assert_ok();
    let body = claimed_again.json();
    assert_eq!(body["job"]["id"].as_u64(), Some(second.id));
    let second_token = body["job"]["lock_token"].as_str().expect("lock token").to_owned();

    let none_left = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    none_left.assert_ok();
    assert!(none_left.json()["job"].is_null());

    app.post(format!("/api/worker/jobs/{}/progress", first.id))
        .token("worker-secret")
        .json(json!({ "progress": 50, "lock_token": lock_token }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": first.id, "status": "running", "progress": 50 }));

    app.post(format!("/api/worker/jobs/{}/progress", second.id))
        .token("worker-secret")
        .json(json!({ "progress": 10, "lock_token": lock_token }))
        .await
        .assert_status(StatusCode::CONFLICT);

    for _ in 0..2 {
        app.post(format!("/api/worker/jobs/{}/complete", first.id))
            .token("worker-secret")
            .json(json!({
                "lock_token": lock_token,
                "duration_seconds": 100,
                "playlist_key": "hls/master.m3u8",
            }))
            .await
            .assert_ok()
            .assert_json(json!({ "id": first.id, "status": "completed" }));
    }

    let first = ProcessingJob::find_or_fail(first.id).await?;
    assert_eq!(first.status, ProcessingStatus::Completed);
    assert_eq!(first.progress, 100);
    assert!(first.locked_at.is_none());
    assert!(first.lock_token.is_none());

    app.post(format!("/api/worker/jobs/{}/fail", second.id))
        .token("worker-secret")
        .json(json!({ "lock_token": second_token, "error": "ffmpeg falhou" }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": second.id, "status": "failed" }));

    for _ in 0..2 {
        app.post(format!("/api/worker/jobs/{}/fail", second.id))
            .token("worker-secret")
            .json(json!({ "lock_token": second_token, "error": "ffmpeg falhou" }))
            .await
            .assert_ok();
    }

    let second = ProcessingJob::find_or_fail(second.id).await?;
    assert_eq!(second.status, ProcessingStatus::Failed);
    assert!(second.locked_at.is_none());
    assert!(second.lock_token.is_none());
    assert!(second.error.is_some());

    app.assert_database_count("processing_jobs", 2).await;

    Ok(())
}

#[laravel::test(app = app_with_worker)]
async fn stuck_jobs_return_to_the_queue(app: Application) -> laravel::Result<()> {
    let (job, _upload) = create_job("stuck.mp4").await?;

    let claimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed.assert_ok();
    let first_token = claimed.json()["job"]["lock_token"]
        .as_str()
        .expect("lock token")
        .to_owned();
    assert_eq!(claimed.json()["job"]["id"].as_u64(), Some(job.id));

    let nothing = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    nothing.assert_ok();
    assert!(nothing.json()["job"].is_null());

    app.travel(901.seconds());

    let reclaimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    reclaimed.assert_ok();
    let body = reclaimed.json();
    assert_eq!(body["job"]["id"].as_u64(), Some(job.id));
    assert_eq!(body["job"]["attempts"], 2);
    let second_token = body["job"]["lock_token"].as_str().expect("lock token").to_owned();
    assert_ne!(first_token, second_token);

    app.post(format!("/api/worker/jobs/{}/progress", job.id))
        .token("worker-secret")
        .json(json!({ "progress": 50, "lock_token": first_token }))
        .await
        .assert_status(StatusCode::CONFLICT);

    app.post(format!("/api/worker/jobs/{}/complete", job.id))
        .token("worker-secret")
        .json(json!({
            "lock_token": second_token,
            "duration_seconds": 100,
            "playlist_key": "hls/master.m3u8",
        }))
        .await
        .assert_ok();

    let job = ProcessingJob::find_or_fail(job.id).await?;
    assert_eq!(job.status, ProcessingStatus::Completed);
    assert_eq!(job.attempts, 2);

    Ok(())
}

#[laravel::test(app = app_with_worker)]
async fn completing_a_job_saves_duration_playlist_captions_and_enables_threshold(
    app: Application,
) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (job, _upload) = create_job("video.mp4").await?;

    let claimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed.assert_ok();
    let lock_token = claimed.json()["job"]["lock_token"]
        .as_str()
        .expect("lock token")
        .to_owned();
    let complete_url = format!("/api/worker/jobs/{}/complete", job.id);

    for payload in [
        json!({ "lock_token": lock_token.clone(), "playlist_key": "hls/master.m3u8" }),
        json!({
            "lock_token": lock_token.clone(),
            "duration_seconds": 0,
            "playlist_key": "hls/master.m3u8",
        }),
        json!({
            "lock_token": lock_token.clone(),
            "duration_seconds": -10,
            "playlist_key": "hls/master.m3u8",
        }),
        json!({
            "lock_token": lock_token.clone(),
            "duration_seconds": 3000000000_i64,
            "playlist_key": "hls/master.m3u8",
        }),
    ] {
        app.post(&complete_url)
            .token("worker-secret")
            .json(payload)
            .await
            .assert_unprocessable();
    }

    let unfinished = ProcessingJob::find_or_fail(job.id).await?;
    assert_eq!(unfinished.status, ProcessingStatus::Running);

    let playlist_key = format!("videos/lessons/{}/hls/master.m3u8", job.lesson_id);
    let captions_key = format!("videos/lessons/{}/captions.vtt", job.lesson_id);
    app.post(&complete_url)
        .token("worker-secret")
        .json(json!({
            "lock_token": lock_token,
            "duration_seconds": 100,
            "playlist_key": playlist_key.clone(),
            "captions_key": captions_key.clone(),
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "id": job.id, "status": "completed" }));

    let lesson = Lesson::find_or_fail(job.lesson_id).await?;
    assert_eq!(lesson.duration_seconds, 100);
    assert_eq!(lesson.playlist_key.as_deref(), Some(playlist_key.as_str()));
    assert_eq!(lesson.captions_key.as_deref(), Some(captions_key.as_str()));

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 90 }))
        .await
        .assert_ok()
        .assert_json_path("completed", true);

    Ok(())
}

#[laravel::test(app = app_with_worker)]
async fn older_job_cannot_overwrite_newer_job_artifacts(app: Application) -> laravel::Result<()> {
    let (old_job, _old_upload) = create_job("old.mp4").await?;
    let lesson = Lesson::find_or_fail(old_job.lesson_id).await?;
    let new_upload = create!(Upload {
        lesson: &lesson,
        object_key: format!("videos/lessons/{}/new.mp4", lesson.id),
        multipart_upload_id: "multipart-2",
        filename: "new.mp4",
        parts_total: 1,
    })
    .await?;
    let new_job = create!(ProcessingJob {
        lesson: &lesson,
        upload: &new_upload,
    })
    .await?;

    let claimed_old = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed_old.assert_ok();
    assert_eq!(claimed_old.json()["job"]["id"].as_u64(), Some(old_job.id));
    let old_token = claimed_old.json()["job"]["lock_token"]
        .as_str()
        .expect("old lock token")
        .to_owned();

    let claimed_new = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed_new.assert_ok();
    assert_eq!(claimed_new.json()["job"]["id"].as_u64(), Some(new_job.id));
    let new_token = claimed_new.json()["job"]["lock_token"]
        .as_str()
        .expect("new lock token")
        .to_owned();

    app.post(format!("/api/worker/jobs/{}/complete", new_job.id))
        .token("worker-secret")
        .json(json!({
            "lock_token": new_token,
            "duration_seconds": 200,
            "playlist_key": "hls/new.m3u8",
        }))
        .await
        .assert_ok();

    app.post(format!("/api/worker/jobs/{}/complete", old_job.id))
        .token("worker-secret")
        .json(json!({
            "lock_token": old_token,
            "duration_seconds": 100,
            "playlist_key": "hls/old.m3u8",
        }))
        .await
        .assert_ok();

    let lesson = Lesson::find_or_fail(lesson.id).await?;
    assert_eq!(lesson.duration_seconds, 200);
    assert_eq!(lesson.playlist_key.as_deref(), Some("hls/new.m3u8"));
    let old_job = ProcessingJob::find_or_fail(old_job.id).await?;
    assert_eq!(old_job.status, ProcessingStatus::Completed);

    Ok(())
}

#[laravel::test(app = app_with_two_worker_attempts)]
async fn expired_jobs_fail_at_max_attempts_and_do_not_block_others(app: Application) -> laravel::Result<()> {
    let (stuck, _stuck_upload) = create_job("stuck.mp4").await?;
    let (next, _next_upload) = create_job("next.mp4").await?;

    for _ in 0..2 {
        let claimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
        claimed.assert_ok();
        assert_eq!(claimed.json()["job"]["id"].as_u64(), Some(stuck.id));
        app.travel(901.seconds());
    }

    let claimed = app.post("/api/worker/jobs/claim").token("worker-secret").await;
    claimed.assert_ok();
    assert_eq!(claimed.json()["job"]["id"].as_u64(), Some(next.id));
    assert_eq!(claimed.json()["job"]["attempts"], 1);

    let stuck = ProcessingJob::find_or_fail(stuck.id).await?;
    assert_eq!(stuck.status, ProcessingStatus::Failed);
    assert_eq!(stuck.attempts, 2);
    assert!(
        stuck
            .error
            .as_deref()
            .is_some_and(|error| error.contains("máximo de tentativas"))
    );
    assert!(stuck.locked_at.is_none());
    assert!(stuck.lock_token.is_none());

    let next = ProcessingJob::find_or_fail(next.id).await?;
    assert_eq!(next.status, ProcessingStatus::Running);
    assert_eq!(next.attempts, 1);

    Ok(())
}
