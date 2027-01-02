use app::models::{Course, Lesson, Module, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;
use laravel::time::civil;

fn at(day: i8) -> ZonedDateTime {
    civil::date(2026, 1, day)
        .at(10, 0, 0, 0)
        .in_tz("UTC")
        .expect("valid timezone")
}

async fn course_with_lessons(title: &str, lessons: &[&str]) -> laravel::Result<Course> {
    let course = create!(Course {
        title: title,
        published: true,
    })
    .await?;
    let module = create!(Module {
        course: &course,
        title: format!("Módulo {title}"),
    })
    .await?;
    for lesson_title in lessons {
        create!(Lesson {
            module: &module,
            title: *lesson_title,
            published: true,
            duration_seconds: 10_000,
        })
        .await?;
    }
    Ok(course)
}

#[laravel::test]
async fn guests_cannot_see_history(app: Application) {
    app.get("/history").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn empty_history_has_zero_summary_and_an_empty_timeline(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    app.get("/history")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("history/Index")
        .equals("summary.hours", 0)
        .equals("summary.lessons", 0)
        .equals("summary.courses", 0)
        .has_count("activity", 365)
        .has_count("timeline.data", 0)
        .equals("timeline.total", 0);

    Ok(())
}

#[laravel::test]
async fn history_summarises_progress_and_lists_lessons_and_completed_courses(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    let course_a = course_with_lessons("Curso A", &["Aula A1", "Aula A2"]).await?;
    let modules_a = Module::query().filter(Module::course_id.eq(course_a.id)).get().await?;
    let lessons_a = Lesson::query()
        .filter(Lesson::module_id.eq(modules_a[0].id))
        .order_by(Lesson::position.asc())
        .get()
        .await?;

    let course_b = course_with_lessons("Curso B", &["Aula B"]).await?;
    let modules_b = Module::query().filter(Module::course_id.eq(course_b.id)).get().await?;
    let lesson_b = Lesson::query()
        .filter(Lesson::module_id.eq(modules_b[0].id))
        .get()
        .await?
        .remove(0);

    app.travel_to(at(1));
    app.put(format!("/lessons/{}/progress", lessons_a[0].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 3600, "completed": true }))
        .await
        .assert_ok();

    app.travel_to(at(2));
    app.put(format!("/lessons/{}/progress", lessons_a[1].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 1800, "completed": true }))
        .await
        .assert_ok();

    app.travel_to(at(3));
    app.put(format!("/lessons/{}/progress", lesson_b.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 3600 }))
        .await
        .assert_ok();

    app.get("/history")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("history/Index")
        .equals("summary.hours", 2)
        .equals("summary.lessons", 3)
        .equals("summary.courses", 1)
        .has_count("activity", 365)
        .equals("timeline.total", 4)
        .has_count("timeline.data", 4)
        .equals("timeline.data.0.kind", "lesson")
        .equals("timeline.data.0.title", "Aula B")
        .equals("timeline.data.0.courseTitle", "Curso B")
        .equals("timeline.data.1.kind", "course")
        .equals("timeline.data.1.title", "Curso A")
        .equals("timeline.data.2.kind", "lesson")
        .equals("timeline.data.2.title", "Aula A2")
        .equals("timeline.data.3.title", "Aula A1");

    Ok(())
}

#[laravel::test]
async fn history_is_paginated(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = course_with_lessons("Curso longo", &[]).await?;
    let module = Module::query()
        .filter(Module::course_id.eq(course.id))
        .get()
        .await?
        .remove(0);
    for index in 0..16 {
        let lesson = create!(Lesson {
            module: &module,
            title: format!("Aula {index:02}"),
            published: true,
            duration_seconds: 1_000,
        })
        .await?;
        app.put(format!("/lessons/{}/progress", lesson.id))
            .acting_as(&student)
            .json(json!({ "position_seconds": 100, "completed": true }))
            .await
            .assert_ok();
    }

    app.get("/history")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("history/Index")
        .has_count("timeline.data", 15)
        .equals("timeline.total", 17)
        .equals("timeline.current_page", 1);

    app.get("/history?page=2")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("history/Index")
        .has_count("timeline.data", 2)
        .equals("timeline.current_page", 2)
        .equals("summary.lessons", 16)
        .equals("summary.courses", 1);

    Ok(())
}
