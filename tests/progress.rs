use app::models::{Course, Lesson, LessonProgress, Module, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn lesson_with_duration(duration_seconds: i64) -> laravel::Result<(Course, Lesson)> {
    let course = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula",
        duration_seconds: duration_seconds,
        published: true,
    })
    .await?;
    Ok((course, lesson))
}

#[laravel::test]
async fn guests_cannot_see_progress(app: Application) -> laravel::Result<()> {
    let (_course, lesson) = lesson_with_duration(100).await?;

    app.get(format!("/lessons/{}/progress", lesson.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn students_save_and_get_their_progress(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_duration(100).await?;

    app.get(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json(json!({
            "lessonId": lesson.id,
            "positionSeconds": 0,
            "completed": false,
            "coursePercent": 0,
        }));

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 42 }))
        .await
        .assert_ok()
        .assert_json(json!({
            "lessonId": lesson.id,
            "positionSeconds": 42,
            "completed": false,
            "coursePercent": 0,
        }));

    app.get(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json(json!({
            "lessonId": lesson.id,
            "positionSeconds": 42,
            "completed": false,
            "coursePercent": 0,
        }));

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&student)
        .json(json!({ "completed": true }))
        .await
        .assert_ok()
        .assert_json(json!({
            "lessonId": lesson.id,
            "positionSeconds": 42,
            "completed": true,
            "coursePercent": 100,
        }));

    let progress =
        LessonProgress::first_where(LessonProgress::user_id.eq(student.id) & LessonProgress::lesson_id.eq(lesson.id))
            .await?
            .expect("progress was saved");
    assert_eq!(progress.position_seconds, 42);
    assert!(progress.completed);
    assert!(progress.completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn completing_lessons_updates_the_course_percentage(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (course, first) = lesson_with_duration(100).await?;
    let module = Module::first_where(Module::course_id.eq(course.id))
        .await?
        .expect("module exists");
    let second = create!(Lesson {
        module: &module,
        title: "Segunda",
        duration_seconds: 100,
        published: true,
    })
    .await?;
    let draft = create!(Lesson {
        module: &module,
        title: "Rascunho",
        duration_seconds: 100,
        published: false,
    })
    .await?;

    app.get(format!("/lessons/{}/progress", draft.id))
        .acting_as(&student)
        .await
        .assert_not_found();
    app.put(format!("/lessons/{}/progress", draft.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 90 }))
        .await
        .assert_not_found();

    app.put(format!("/lessons/{}/progress", first.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 89 }))
        .await
        .assert_ok()
        .assert_json(json!({
            "positionSeconds": 89,
            "completed": false,
            "coursePercent": 0,
        }));

    app.put(format!("/lessons/{}/progress", first.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 90 }))
        .await
        .assert_ok()
        .assert_json(json!({
            "positionSeconds": 90,
            "completed": true,
            "coursePercent": 50,
        }));

    app.put(format!("/lessons/{}/progress", second.id))
        .acting_as(&student)
        .json(json!({ "completed": true }))
        .await
        .assert_ok()
        .assert_json(json!({
            "completed": true,
            "coursePercent": 100,
        }));

    Ok(())
}

#[laravel::test]
async fn students_only_see_their_own_progress(app: Application) -> laravel::Result<()> {
    let ana = User::factory().student().create().await?;
    let bruno = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_duration(100).await?;

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&ana)
        .json(json!({ "position_seconds": 70, "completed": true }))
        .await
        .assert_ok();

    app.get(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_json(json!({
            "lessonId": lesson.id,
            "positionSeconds": 0,
            "completed": false,
            "coursePercent": 0,
        }));

    app.put(format!("/lessons/{}/progress", lesson.id))
        .acting_as(&bruno)
        .json(json!({ "position_seconds": 10 }))
        .await
        .assert_ok()
        .assert_json(json!({
            "positionSeconds": 10,
            "completed": false,
            "coursePercent": 0,
        }));

    app.assert_database_count("lesson_progresses", 2).await;

    Ok(())
}
