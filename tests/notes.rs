use app::models::{Course, Lesson, Module, Note, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn lesson_with_course(published: bool) -> laravel::Result<(Course, Lesson)> {
    let course = create!(Course {
        title: "Curso de exemplo",
        published,
    })
    .await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo de exemplo",
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula de exemplo",
        published,
    })
    .await?;
    Ok((course, lesson))
}

#[laravel::test]
async fn guests_cannot_access_notes(app: Application) -> laravel::Result<()> {
    let (_course, lesson) = lesson_with_course(true).await?;

    app.get("/notes").await.assert_redirect_to("/login");
    app.get(format!("/lessons/{}/notes", lesson.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/lessons/{}/notes", lesson.id))
        .json(json!({ "second": 10, "text": "Nota" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn students_create_update_and_delete_notes_with_their_second(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_course(true).await?;

    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .json(json!({ "second": 42, "text": "  Rever isto  " }))
        .await
        .assert_created()
        .assert_json_path("second", 42)
        .assert_json_path("text", "Rever isto");

    let note = Note::first_where(Note::user_id.eq(student.id) & Note::lesson_id.eq(lesson.id))
        .await?
        .expect("note was saved");
    assert_eq!(note.second, 42);
    assert_eq!(note.text, "Rever isto");

    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .json(json!({ "second": 10, "text": "Outra nota" }))
        .await
        .assert_created();

    app.get(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("0.second", 10)
        .assert_json_path("0.text", "Outra nota")
        .assert_json_path("1.second", 42)
        .assert_json_path("1.text", "Rever isto");

    app.put(format!("/notes/{}", note.id))
        .acting_as(&student)
        .json(json!({ "second": 55, "text": "Nota actualizada" }))
        .await
        .assert_ok()
        .assert_json_path("second", 55)
        .assert_json_path("text", "Nota actualizada");

    app.patch(format!("/notes/{}", note.id))
        .acting_as(&student)
        .json(json!({ "text": "Só o texto" }))
        .await
        .assert_ok()
        .assert_json_path("second", 55)
        .assert_json_path("text", "Só o texto");

    app.delete(format!("/notes/{}", note.id))
        .acting_as(&student)
        .await
        .assert_no_content();

    assert!(Note::find(note.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn students_never_see_or_change_another_students_notes(app: Application) -> laravel::Result<()> {
    let ana = User::factory().student().create().await?;
    let bruno = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_course(true).await?;

    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&ana)
        .json(json!({ "second": 30, "text": "Nota da Ana" }))
        .await
        .assert_created();

    let note = Note::first_where(Note::user_id.eq(ana.id))
        .await?
        .expect("note was saved");

    app.get(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_json(json!([]));

    app.get("/notes")
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_inertia()
        .component("notes/Index")
        .has_count("notes.data", 0);

    app.put(format!("/notes/{}", note.id))
        .acting_as(&bruno)
        .json(json!({ "text": "Alterada pelo Bruno" }))
        .await
        .assert_not_found();

    app.delete(format!("/notes/{}", note.id))
        .acting_as(&bruno)
        .await
        .assert_not_found();

    let unchanged = Note::find(note.id).await?.expect("note still exists");
    assert_eq!(unchanged.text, "Nota da Ana");

    Ok(())
}

#[laravel::test]
async fn notes_page_lists_the_students_notes_and_searches_by_text(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_course(true).await?;

    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .json(json!({ "second": 15, "text": "Primeira nota" }))
        .await
        .assert_created();
    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .json(json!({ "second": 25, "text": "Segunda nota" }))
        .await
        .assert_created();

    app.get("/notes")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("notes/Index")
        .has_count("notes.data", 2)
        .equals("notes.data.0.second", 25)
        .equals("notes.data.0.lessonId", lesson.id)
        .equals("notes.data.0.lessonTitle", "Aula de exemplo")
        .equals("notes.data.0.courseTitle", "Curso de exemplo")
        .equals("filters.q", "");

    app.get("/notes?q=primeira")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("notes/Index")
        .has_count("notes.data", 1)
        .equals("notes.data.0.text", "Primeira nota")
        .equals("filters.q", "primeira");

    Ok(())
}

#[laravel::test]
async fn students_cannot_note_unpublished_lessons(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let (_course, lesson) = lesson_with_course(false).await?;

    app.post(format!("/lessons/{}/notes", lesson.id))
        .acting_as(&student)
        .json(json!({ "second": 10, "text": "Nota" }))
        .await
        .assert_not_found();

    Ok(())
}
