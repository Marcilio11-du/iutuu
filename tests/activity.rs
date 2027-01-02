use app::actions::activity;
use app::models::{Activity, Course, Lesson, Module, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil::{self, date};

fn at(year: i16, month: i8, day: i8) -> ZonedDateTime {
    civil::date(year, month, day)
        .at(12, 0, 0, 0)
        .in_tz("UTC")
        .expect("valid timezone")
}

#[laravel::test]
async fn streak_counts_consecutive_days_and_breaks_on_a_gap(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    activity::record_on(&student, date(2026, 1, 8), 1_800).await?;
    activity::record_on(&student, date(2026, 1, 9), 3_600).await?;
    activity::record_on(&student, date(2026, 1, 10), 1_200).await?;

    app.travel_to(at(2026, 1, 10));
    let summary = activity::summary(student.id).await?;

    assert_eq!(summary.streak.current, 3);
    assert_eq!(summary.streak.best, 3);
    assert!(summary.streak.today_done);
    assert_eq!(summary.streak.week_days, [false, false, false, true, true, true, false]);
    assert_eq!(summary.activity.len(), 365);
    let last = summary.activity.last().expect("grid has 365 days");
    assert_eq!(last.date, date(2026, 1, 10));
    assert_eq!(last.minutes, 20);

    Ok(())
}

#[laravel::test]
async fn streak_counts_yesterday_until_today_is_studied_and_resets_after_a_gap(
    app: Application,
) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    activity::record_on(&student, date(2026, 1, 8), 600).await?;
    activity::record_on(&student, date(2026, 1, 9), 600).await?;

    app.travel_to(at(2026, 1, 10));
    let summary = activity::summary(student.id).await?;
    assert_eq!(summary.streak.current, 2);
    assert!(!summary.streak.today_done);

    let other = User::factory().student().create().await?;
    activity::record_on(&other, date(2026, 1, 1), 600).await?;
    activity::record_on(&other, date(2026, 1, 2), 600).await?;
    activity::record_on(&other, date(2026, 1, 3), 600).await?;
    activity::record_on(&other, date(2026, 1, 7), 600).await?;
    activity::record_on(&other, date(2026, 1, 8), 600).await?;

    let summary = activity::summary(other.id).await?;
    assert_eq!(summary.streak.current, 0);
    assert_eq!(summary.streak.best, 3);

    Ok(())
}

#[laravel::test]
async fn activity_endpoint_returns_the_streak_and_the_daily_grid(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    activity::record_on(&student, date(2026, 1, 9), 600).await?;
    activity::record_on(&student, date(2026, 1, 10), 900).await?;
    app.travel_to(at(2026, 1, 10));

    app.get("/activity")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("streak.current", 2)
        .assert_json_path("streak.best", 2)
        .assert_json_path("streak.todayDone", true)
        .assert_json_count_at("activity", 365)
        .assert_json_path("activity.363.date", "2026-01-09")
        .assert_json_path("activity.363.minutes", 10)
        .assert_json_path("activity.364.date", "2026-01-10")
        .assert_json_path("activity.364.minutes", 15);

    app.get("/courses")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .equals("streak.current", 2)
        .has_count("activity", 365);

    Ok(())
}

#[laravel::test]
async fn saving_progress_records_studied_minutes_today(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula",
        duration_seconds: 1_000,
        published: true,
    })
    .await?;

    app.travel_to(at(2026, 1, 10));

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 600 }))
        .await
        .assert_ok();
    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 900 }))
        .await
        .assert_ok();
    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 800 }))
        .await
        .assert_ok();

    let activity = Activity::first_where(Activity::user_id.eq(student.id))
        .await?
        .expect("activity was recorded");
    assert_eq!(activity.date, date(2026, 1, 10));
    assert_eq!(activity.seconds, 60);

    app.get("/activity")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("streak.current", 1)
        .assert_json_path("streak.todayDone", true)
        .assert_json_path("activity.364.minutes", 1);

    Ok(())
}

#[laravel::test]
async fn activity_day_uses_luanda_local_date(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let utc_before_midnight = civil::date(2026, 1, 9)
        .at(23, 30, 0, 0)
        .in_tz("UTC")
        .expect("valid timezone");
    app.travel_to(utc_before_midnight);

    activity::record(&student, 60).await?;

    let activity = Activity::first_where(Activity::user_id.eq(student.id))
        .await?
        .expect("activity was recorded");
    assert_eq!(activity.date, date(2026, 1, 10));
    let summary = activity::summary(student.id).await?;
    assert!(summary.streak.today_done);

    Ok(())
}

#[laravel::test]
async fn progress_caps_seeks_and_overflowing_positions(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula curta",
        duration_seconds: 100,
        published: true,
    })
    .await?;
    app.travel_to(at(2026, 1, 10));

    for (position, expected_position) in [
        (100_i64, 100_i64),
        (1_000_000_000_i64, 100),
        (i64::MAX, 100),
        (0, 0),
        (i64::MAX, 100),
    ] {
        app.put(format!("/lessons/{}/progress", lesson.id))
            .acting_as(&student)
            .json(json!({ "position_seconds": position }))
            .await
            .assert_ok()
            .assert_json_path("positionSeconds", expected_position);
    }

    let activity = Activity::first_where(Activity::user_id.eq(student.id))
        .await?
        .expect("activity was recorded");
    assert_eq!(activity.seconds, 60);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_activity(app: Application) {
    app.get("/activity").await.assert_redirect_to("/login");
}
