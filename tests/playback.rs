use app::models::{Course, Lesson, Module, User};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil;

fn at(hour: i8, minute: i8) -> laravel::time::ZonedDateTime {
    civil::date(2026, 1, 10)
        .at(hour, minute, 0, 0)
        .in_tz("UTC")
        .expect("valid timezone")
}

async fn lesson_with_playlist(published: bool) -> laravel::Result<Lesson> {
    let course = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    create!(Lesson {
        module: &module,
        title: "Aula",
        published: published,
        playlist_key: Some("videos/lessons/1/hls/master.m3u8"),
    })
    .await
}

#[laravel::test]
async fn guests_cannot_get_playback_urls(app: Application) -> laravel::Result<()> {
    let lesson = lesson_with_playlist(true).await?;

    app.get(format!("/lessons/{}/playback", lesson.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn students_get_signed_playback_urls_and_can_renew_them(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("r2")?;
    let student = User::factory().student().create().await?;
    let lesson = lesson_with_playlist(true).await?;
    app.travel_to(at(10, 0));

    let first = app
        .get(format!("/lessons/{}/playback", lesson.id))
        .acting_as(&student)
        .await;
    first.assert_ok();
    let first_json = first.json();
    let first_url = first_json["playlistUrl"].as_str().expect("playlist url").to_owned();
    let first_expiry = first_json["expiresAt"].as_str().expect("expiry").to_owned();
    assert!(first_url.contains("videos/lessons/1/hls/master.m3u8"));
    assert!(first_url.contains("operation=download"));
    assert!(first_url.contains("expires="));

    app.travel_to(at(10, 1));
    let second = app
        .get(format!("/lessons/{}/playback", lesson.id))
        .acting_as(&student)
        .await;
    second.assert_ok();
    let second_json = second.json();
    let second_url = second_json["playlistUrl"].as_str().expect("playlist url").to_owned();
    let second_expiry = second_json["expiresAt"].as_str().expect("expiry").to_owned();
    assert_ne!(first_url, second_url);
    assert_ne!(first_expiry, second_expiry);
    assert!(first_url.split('?').next() == second_url.split('?').next());

    Ok(())
}

#[laravel::test]
async fn students_cannot_play_hidden_lessons_or_lessons_without_video(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("r2")?;
    let student = User::factory().student().create().await?;
    let draft = lesson_with_playlist(false).await?;

    app.get(format!("/lessons/{}/playback", draft.id))
        .acting_as(&student)
        .await
        .assert_not_found();

    let hidden_course = Course::factory().create().await?;
    let hidden_module = create!(Module {
        course: &hidden_course,
        title: "Módulo"
    })
    .await?;
    let hidden_lesson = create!(Lesson {
        module: &hidden_module,
        title: "Aula",
        published: true,
        playlist_key: Some("videos/lessons/hidden/hls/master.m3u8"),
    })
    .await?;
    app.get(format!("/lessons/{}/playback", hidden_lesson.id))
        .acting_as(&student)
        .await
        .assert_not_found();

    let ready = lesson_with_playlist(true).await?;
    app.get(format!("/lessons/{}/playback", ready.id))
        .acting_as(&student)
        .await
        .assert_ok();
    let empty = create!(Lesson {
        module: &Module::find_or_fail(ready.module_id).await?,
        title: "Sem vídeo",
        published: true,
    })
    .await?;
    app.get(format!("/lessons/{}/playback", empty.id))
        .acting_as(&student)
        .await
        .assert_status(StatusCode::CONFLICT);

    Ok(())
}
