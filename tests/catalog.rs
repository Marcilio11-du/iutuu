use app::models::{Course, Lesson, Module, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn add_lessons(course: &Course, durations: &[i64]) -> laravel::Result<Vec<Lesson>> {
    let module = create!(Module {
        course,
        title: "Módulo"
    })
    .await?;
    let mut lessons = Vec::new();
    for (index, duration) in durations.iter().enumerate() {
        lessons.push(
            create!(Lesson {
                module: &module,
                title: format!("Aula {}", index + 1),
                published: true,
                duration_seconds: *duration,
            })
            .await?,
        );
    }
    Ok(lessons)
}

#[laravel::test]
async fn guests_cannot_see_the_catalog(app: Application) {
    app.get("/courses").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn students_list_published_courses_and_search_by_title(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let rust = create!(Course {
        title: "Curso de Rust",
        description: "Rust",
        published: true,
    })
    .await?;
    create!(Course {
        title: "Curso de Python",
        description: "Python",
        published: true,
    })
    .await?;
    create!(Course {
        title: "Rascunho de Rust",
        description: "Rascunho",
        published: false,
    })
    .await?;

    app.get("/courses")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 2)
        .equals("filters.q", "")
        .equals("filters.state", "all");

    app.get("/courses?q=rust")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 1)
        .equals("courses.data.0.id", rust.id)
        .equals("filters.q", "rust");

    Ok(())
}

#[laravel::test]
async fn catalog_reports_progress_filters_by_state_and_continues_watching(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    let in_progress = create!(Course {
        title: "Em curso",
        published: true,
    })
    .await?;
    let in_progress_lessons = add_lessons(&in_progress, &[100, 200]).await?;

    let done = create!(Course {
        title: "Concluído",
        published: true,
    })
    .await?;
    let done_lessons = add_lessons(&done, &[50]).await?;

    let _not_started = create!(Course {
        title: "Por começar",
        published: true,
    })
    .await?;

    app.put(format!("/lessons/{}/progress", in_progress_lessons[0].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 100, "completed": true }))
        .await
        .assert_ok();

    app.put(format!("/lessons/{}/progress", done_lessons[0].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 25, "completed": true }))
        .await
        .assert_ok();

    app.get("/courses")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 3)
        .equals("courses.data.0.lessonsCount", 1)
        .equals("courses.data.0.durationSeconds", 50)
        .equals("courses.data.0.progressPercent", 100)
        .equals("courses.data.1.lessonsCount", 2)
        .equals("courses.data.1.durationSeconds", 300)
        .equals("courses.data.1.progressPercent", 50)
        .equals("continueWatching.lesson.id", done_lessons[0].id)
        .equals("continueWatching.course.id", done.id)
        .equals("continueWatching.moduleTitle", "Módulo")
        .equals("continueWatching.positionSeconds", 25)
        .equals("continueWatching.durationSeconds", 50);

    app.get("/courses?state=in_progress")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 1)
        .equals("courses.data.0.id", in_progress.id)
        .equals("filters.state", "in_progress");

    app.get("/courses?state=done")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 1)
        .equals("courses.data.0.id", done.id)
        .equals("courses.data.0.progressPercent", 100)
        .equals("filters.state", "done");

    Ok(())
}

#[laravel::test]
async fn catalog_paginates_courses(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    for index in 0..16 {
        create!(Course {
            title: format!("Curso {index:02}"),
            published: true,
        })
        .await?;
    }

    app.get("/courses?page=2")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .equals("courses.current_page", 2)
        .has_count("courses.data", 1)
        .equals("courses.total", 16);

    Ok(())
}

#[laravel::test]
async fn course_show_reports_lesson_statuses_and_the_next_lesson(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = create!(Course {
        title: "Curso",
        published: true,
    })
    .await?;
    let lessons = add_lessons(&course, &[100, 200, 300]).await?;

    app.put(format!("/lessons/{}/progress", lessons[0].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 100, "completed": true }))
        .await
        .assert_ok();
    app.put(format!("/lessons/{}/progress", lessons[1].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 15 }))
        .await
        .assert_ok();

    app.get(format!("/courses/{}", course.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Show")
        .equals("course.id", course.id)
        .equals("course.progressPercent", 33)
        .has_count("course.modules.0.lessons", 3)
        .equals("course.modules.0.lessons.0.status", "done")
        .equals("course.modules.0.lessons.1.status", "in_progress")
        .equals("course.modules.0.lessons.2.status", "not_started")
        .equals("nextLessonId", lessons[1].id);

    Ok(())
}

#[laravel::test]
async fn catalog_ignores_draft_lessons_and_falls_back_for_continue_watching(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;

    let visible = create!(Course {
        title: "Visível",
        published: true,
    })
    .await?;
    let module = create!(Module {
        course: &visible,
        title: "Módulo",
    })
    .await?;
    let visible_lesson = create!(Lesson {
        module: &module,
        title: "Publicada",
        published: true,
        duration_seconds: 100,
    })
    .await?;
    create!(Lesson {
        module: &module,
        title: "Rascunho",
        published: false,
        duration_seconds: 500,
    })
    .await?;

    app.put(format!("/lessons/{}/progress", visible_lesson.id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 100, "completed": true }))
        .await
        .assert_ok();

    let mut other = create!(Course {
        title: "Outro",
        published: true,
    })
    .await?;
    let other_lessons = add_lessons(&other, &[100]).await?;
    app.put(format!("/lessons/{}/progress", other_lessons[0].id))
        .acting_as(&student)
        .json(json!({ "position_seconds": 50 }))
        .await
        .assert_ok();

    update!(other { published: false }).await?;

    app.get("/courses")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 1)
        .equals("courses.data.0.id", visible.id)
        .equals("courses.data.0.lessonsCount", 1)
        .equals("courses.data.0.durationSeconds", 100)
        .equals("courses.data.0.progressPercent", 100)
        .equals("continueWatching.lesson.id", visible_lesson.id)
        .equals("continueWatching.course.id", visible.id);

    Ok(())
}
