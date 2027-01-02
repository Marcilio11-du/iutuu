use app::models::{Course, Lesson, Module, User};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil;

const MASTER_KEY: &str = "videos/lessons/1/hls/master.m3u8";

fn at(hour: i8, minute: i8) -> laravel::time::ZonedDateTime {
    civil::date(2026, 1, 10)
        .at(hour, minute, 0, 0)
        .in_tz("UTC")
        .expect("valid timezone")
}

async fn lesson_with_playlist(published: bool, duration_seconds: i64) -> laravel::Result<Lesson> {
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
        duration_seconds: duration_seconds,
        playlist_key: Some(MASTER_KEY),
    })
    .await
}

async fn seed_hls(disk: &storage::FakeDisk) -> laravel::Result<()> {
    disk.put(
        MASTER_KEY,
        "#EXTM3U\n\
        #EXT-X-STREAM-INF:BANDWIDTH=800000,RESOLUTION=640x360\n\
        360p/index.m3u8\n\
        #EXT-X-STREAM-INF:BANDWIDTH=1600000,RESOLUTION=1280x720\n\
        720p/index.m3u8\n",
    )
    .await?;
    disk.put(
        "videos/lessons/1/hls/360p/index.m3u8",
        "#EXTM3U\n#EXT-X-TARGETDURATION:10\n#EXTINF:10.0,\nseg0.ts\n#EXTINF:10.0,\nseg1.ts\n#EXT-X-ENDLIST\n",
    )
    .await?;
    disk.put(
        "videos/lessons/1/hls/720p/index.m3u8",
        "#EXTM3U\n#EXT-X-TARGETDURATION:10\n#EXTINF:10.0,\nseg0.ts\n#EXT-X-ENDLIST\n",
    )
    .await
}

fn uri_lines(body: &str) -> Vec<&str> {
    body.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[laravel::test]
async fn guests_cannot_get_playback_urls_or_playlists(app: Application) -> laravel::Result<()> {
    let lesson = lesson_with_playlist(true, 100).await?;

    app.get(format!("/lessons/{}/playback", lesson.id))
        .await
        .assert_redirect_to("/login");
    app.get(format!("/lessons/{}/playback/playlist", lesson.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn playlists_use_app_urls_for_variants_and_signed_urls_for_every_segment(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("r2")?;
    seed_hls(&disk).await?;
    let student = User::factory().student().create().await?;
    let lesson = lesson_with_playlist(true, 1_800).await?;
    app.travel_to(at(10, 0));

    let response = app
        .get(format!("/lessons/{}/playback", lesson.id))
        .acting_as(&student)
        .await;
    response.assert_ok();
    let playlist_url = response.json()["playlistUrl"]
        .as_str()
        .expect("playlist url")
        .to_owned();
    assert_eq!(playlist_url, format!("/lessons/{}/playback/playlist", lesson.id));

    let master = app.get(&playlist_url).acting_as(&student).await;
    master
        .assert_ok()
        .assert_header("content-type", "application/vnd.apple.mpegurl");
    let master_body = master.text();
    let variants: Vec<String> = uri_lines(&master_body).into_iter().map(str::to_owned).collect();
    assert_eq!(
        variants,
        vec![
            format!("/lessons/{}/playback/playlist?variant=360p/index.m3u8", lesson.id),
            format!("/lessons/{}/playback/playlist?variant=720p/index.m3u8", lesson.id),
        ]
    );

    let now = laravel::now().timestamp().as_second();
    for variant in variants {
        let media = app.get(&variant).acting_as(&student).await;
        media.assert_ok();
        let body = media.text();
        let segments = uri_lines(&body);
        assert!(!segments.is_empty());
        for segment in segments {
            assert!(segment.contains("expires="), "unsigned segment: {segment}");
            assert!(segment.contains("operation=download"), "not a download URL: {segment}");
            let expires: i64 = segment
                .split("expires=")
                .nth(1)
                .and_then(|value| value.split('&').next())
                .and_then(|value| value.parse().ok())
                .expect("expires parameter");
            assert!(expires >= now + 1_800, "segment expires before lesson ends: {segment}");
        }
    }

    Ok(())
}

#[laravel::test]
async fn playback_metadata_renews_and_segment_urls_expire_the_same_lesson(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("r2")?;
    seed_hls(&disk).await?;
    let student = User::factory().student().create().await?;
    let lesson = lesson_with_playlist(true, 1_800).await?;
    app.travel_to(at(10, 0));

    let first = app
        .get(format!("/lessons/{}/playback", lesson.id))
        .acting_as(&student)
        .await;
    first.assert_ok();
    let first_expiry = first.json()["expiresAt"].as_str().expect("expiry").to_owned();
    let first_variant = app
        .get(format!(
            "/lessons/{}/playback/playlist?variant=360p/index.m3u8",
            lesson.id
        ))
        .acting_as(&student)
        .await
        .text();
    let first_segment = uri_lines(&first_variant)[0].to_owned();

    app.travel_to(at(10, 1));
    let second = app
        .get(format!("/lessons/{}/playback", lesson.id))
        .acting_as(&student)
        .await;
    second.assert_ok();
    let second_expiry = second.json()["expiresAt"].as_str().expect("expiry").to_owned();
    let second_variant = app
        .get(format!(
            "/lessons/{}/playback/playlist?variant=360p/index.m3u8",
            lesson.id
        ))
        .acting_as(&student)
        .await
        .text();
    let second_segment = uri_lines(&second_variant)[0].to_owned();

    assert_ne!(first_expiry, second_expiry);
    assert_ne!(first_segment, second_segment);
    assert_ne!(first_segment.split('?').next(), None);
    assert_eq!(first_segment.split('?').next(), second_segment.split('?').next());

    Ok(())
}

#[laravel::test]
async fn students_cannot_play_hidden_lessons_or_lessons_without_video(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("r2")?;
    seed_hls(&disk).await?;
    let student = User::factory().student().create().await?;
    let draft = lesson_with_playlist(false, 100).await?;

    app.get(format!("/lessons/{}/playback", draft.id))
        .acting_as(&student)
        .await
        .assert_not_found();
    app.get(format!("/lessons/{}/playback/playlist", draft.id))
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
        playlist_key: Some(MASTER_KEY),
    })
    .await?;
    app.get(format!("/lessons/{}/playback", hidden_lesson.id))
        .acting_as(&student)
        .await
        .assert_not_found();

    let ready = lesson_with_playlist(true, 100).await?;
    app.get(format!("/lessons/{}/playback", ready.id))
        .acting_as(&student)
        .await
        .assert_ok();
    app.get(format!("/lessons/{}/playback/playlist?variant=../other.m3u8", ready.id))
        .acting_as(&student)
        .await
        .assert_not_found();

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
