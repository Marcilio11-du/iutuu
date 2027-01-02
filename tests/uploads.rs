use app::models::{Course, Lesson, Module, ProcessingJob, ProcessingStatus, Upload, UploadStatus, User};
use app::services::r2::R2Multipart;
use laravel::model::create;
use laravel::testing::{TestResponse, prelude::*};

async fn complete_part(app: &Application, admin: &User, upload_id: u64, part_number: i32, etag: &str) -> TestResponse {
    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(admin)
        .json(json!({ "part_number": part_number, "etag": etag }))
        .await
}

async fn lesson() -> laravel::Result<Lesson> {
    let course = Course::factory().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    create!(Lesson {
        module: &module,
        title: "Aula"
    })
    .await
}

#[laravel::test]
async fn admins_can_upload_in_parts_resume_and_complete(app: Application) -> laravel::Result<()> {
    let _r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let lesson = lesson().await?;

    let created = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 3 }))
        .await;
    created.assert_ok();
    let body = created.json();
    let upload_id = body["id"].as_u64().expect("upload id");
    assert_eq!(body["status"], "uploading");
    assert_eq!(body["partsTotal"], 3);
    assert_eq!(body["partsDone"], 0);
    assert_eq!(body["missingParts"].as_array().unwrap().len(), 3);
    assert!(
        body["missingParts"][0]["url"]
            .as_str()
            .unwrap()
            .contains("partNumber=1")
    );

    let after_first = app
        .patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 1, "etag": "\"etag-1\"" }))
        .await;
    after_first.assert_ok();
    let body = after_first.json();
    assert_eq!(body["partsDone"], 1);
    assert_eq!(body["missingParts"].as_array().unwrap().len(), 2);
    assert_eq!(body["missingParts"][0]["partNumber"], 2);

    let resumed = app.get(format!("/uploads/{upload_id}")).acting_as(&admin).await;
    resumed.assert_ok();
    let body = resumed.json();
    assert_eq!(body["partsDone"], 1);
    assert_eq!(body["missingParts"].as_array().unwrap().len(), 2);
    assert_eq!(body["missingParts"][0]["partNumber"], 2);

    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 2, "etag": "\"etag-2\"" }))
        .await
        .assert_ok();

    let completed = app
        .patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 3, "etag": "\"etag-3\"" }))
        .await;
    completed.assert_ok();
    let body = completed.json();
    assert_eq!(body["status"], "completed");
    assert_eq!(body["partsDone"], 3);
    assert_eq!(body["missingParts"].as_array().unwrap().len(), 0);

    app.assert_database_count("upload_parts", 3).await;
    app.assert_database_count("processing_jobs", 1).await;

    let upload = Upload::find_or_fail(upload_id).await?;
    assert_eq!(upload.filename, "video.mp4");

    let job = ProcessingJob::first_where(ProcessingJob::upload_id.eq(upload_id))
        .await?
        .expect("processing job was created");
    assert_eq!(job.status, ProcessingStatus::Pending);

    let lesson = Lesson::find_or_fail(lesson.id).await?;
    let video_key = lesson.video_key.as_deref().expect("video key");
    assert!(video_key.starts_with(&format!("videos/lessons/{}/", lesson.id)));
    assert!(video_key.ends_with("/video.mp4"));

    app.delete(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .await
        .assert_status(409);
    assert!(Upload::find(upload_id).await?.is_some());
    app.assert_database_count("processing_jobs", 1).await;

    Ok(())
}

#[laravel::test]
async fn only_admins_can_upload(app: Application) -> laravel::Result<()> {
    let _r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;
    let lesson = lesson().await?;

    app.post(format!("/lessons/{}/uploads", lesson.id))
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await
        .assert_unauthorized();
    app.post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&student)
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await
        .assert_forbidden();

    let created = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await;
    created.assert_ok();
    let upload_id = created.json()["id"].as_u64().expect("upload id");

    app.get(format!("/uploads/{upload_id}"))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(&student)
        .json(json!({ "part_number": 1, "etag": "\"etag\"" }))
        .await
        .assert_forbidden();
    app.delete(format!("/uploads/{upload_id}"))
        .acting_as(&student)
        .await
        .assert_forbidden();

    app.assert_database_count("uploads", 1).await;

    Ok(())
}

#[laravel::test]
async fn invalid_parts_are_rejected_and_uploads_can_be_aborted(app: Application) -> laravel::Result<()> {
    let _r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let lesson = lesson().await?;

    let created = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 2 }))
        .await;
    app.post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "../video.mp4", "parts_total": 2 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["filename"]);

    let long_name = "a".repeat(201);
    app.post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": long_name, "parts_total": 2 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["filename"]);

    created.assert_ok();
    let upload_id = created.json()["id"].as_u64().expect("upload id");

    let long_etag = "e".repeat(256);
    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 1, "etag": long_etag }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["etag"]);

    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 3, "etag": "\"etag\"" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["part_number"]);

    app.patch(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .json(json!({ "part_number": 1 }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["etag"]);

    app.delete(format!("/uploads/{upload_id}"))
        .acting_as(&admin)
        .await
        .assert_ok();

    assert!(Upload::find(upload_id).await?.is_none());
    app.assert_database_count("uploads", 0).await;

    Ok(())
}

#[laravel::test]
async fn completion_can_be_retried_when_r2_already_has_the_object(app: Application) -> laravel::Result<()> {
    let r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let lesson = lesson().await?;

    let created = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await;
    created.assert_ok();
    let upload_id = created.json()["id"].as_u64().expect("upload id");
    let upload = Upload::find_or_fail(upload_id).await?;

    r2.complete(
        &upload.object_key,
        &upload.multipart_upload_id,
        &[(1, "\"etag-1\"".to_owned())],
    )
    .await?;

    for _ in 0..2 {
        let retried = app
            .patch(format!("/uploads/{upload_id}"))
            .acting_as(&admin)
            .json(json!({ "part_number": 1, "etag": "\"etag-1\"" }))
            .await;
        retried.assert_ok();
        assert_eq!(retried.json()["status"], "completed");
    }

    let upload = Upload::find_or_fail(upload_id).await?;
    assert_eq!(upload.status, UploadStatus::Completed);
    app.assert_database_count("processing_jobs", 1).await;

    Ok(())
}

#[laravel::test]
async fn uploads_with_the_same_filename_use_distinct_object_keys(app: Application) -> laravel::Result<()> {
    let r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let lesson = lesson().await?;

    let first = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await;
    first.assert_ok();
    let first_id = first.json()["id"].as_u64().expect("upload id");
    complete_part(&app, &admin, first_id, 1, "\"etag-first\"")
        .await
        .assert_ok();
    let first_upload = Upload::find_or_fail(first_id).await?;

    let second = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 1 }))
        .await;
    second.assert_ok();
    let second_id = second.json()["id"].as_u64().expect("upload id");
    let second_upload = Upload::find_or_fail(second_id).await?;
    assert_ne!(first_upload.object_key, second_upload.object_key);

    r2.abort(&second_upload.object_key, &second_upload.multipart_upload_id)
        .await?;
    complete_part(&app, &admin, second_id, 1, "\"etag-second\"")
        .await
        .assert_status(500);

    let second_upload = Upload::find_or_fail(second_id).await?;
    assert_eq!(second_upload.status, UploadStatus::Uploading);
    app.assert_database_count("processing_jobs", 1).await;

    Ok(())
}

#[laravel::test]
async fn simultaneous_final_parts_complete_the_upload_once(app: Application) -> laravel::Result<()> {
    let _r2 = app.swap(R2Multipart::fake());
    let admin = User::factory().admin().create().await?;
    let lesson = lesson().await?;

    let created = app
        .post(format!("/lessons/{}/uploads", lesson.id))
        .acting_as(&admin)
        .json(json!({ "filename": "video.mp4", "parts_total": 2 }))
        .await;
    created.assert_ok();
    let upload_id = created.json()["id"].as_u64().expect("upload id");

    complete_part(&app, &admin, upload_id, 1, "\"etag-1\"")
        .await
        .assert_ok();

    let (first, second) = tokio::join!(
        complete_part(&app, &admin, upload_id, 2, "\"etag-2\""),
        complete_part(&app, &admin, upload_id, 2, "\"etag-2\"")
    );

    first.assert_ok();
    second.assert_ok();
    assert_eq!(first.json()["status"], "completed");
    assert_eq!(second.json()["status"], "completed");

    let upload = Upload::find_or_fail(upload_id).await?;
    assert_eq!(upload.status, UploadStatus::Completed);
    app.assert_database_count("processing_jobs", 1).await;

    Ok(())
}
