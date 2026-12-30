use app::models::{Course, Lesson, Module, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_courses(app: Application) {
    app.get("/courses").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn students_cannot_manage_content(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = Course::factory().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;
    let lesson = create!(Lesson {
        module: &module,
        title: "Aula"
    })
    .await?;

    app.get("/courses/create").acting_as(&student).await.assert_forbidden();
    app.post("/courses")
        .acting_as(&student)
        .form([("title", "Curso")])
        .await
        .assert_forbidden();
    app.get(format!("/courses/{}/edit", course.id))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.put(format!("/courses/{}", course.id))
        .acting_as(&student)
        .form([("title", "Outro")])
        .await
        .assert_forbidden();
    app.delete(format!("/courses/{}", course.id))
        .acting_as(&student)
        .await
        .assert_forbidden();

    app.get(format!("/courses/{}/modules", course.id))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.post(format!("/courses/{}/modules", course.id))
        .acting_as(&student)
        .form([("title", "Outro módulo")])
        .await
        .assert_forbidden();
    app.put(format!("/modules/{}", module.id))
        .acting_as(&student)
        .form([("title", "Outro")])
        .await
        .assert_forbidden();
    app.put(format!("/modules/{}/lessons/reorder", module.id))
        .acting_as(&student)
        .json(json!({ "ids": [lesson.id] }))
        .await
        .assert_forbidden();
    app.put(format!("/lessons/{}", lesson.id))
        .acting_as(&student)
        .form([("title", "Outra")])
        .await
        .assert_forbidden();

    app.assert_database_count("courses", 1).await;
    app.assert_database_count("modules", 1).await;
    app.assert_database_count("lessons", 1).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_courses(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/courses/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Create");

    app.post("/courses")
        .acting_as(&admin)
        .form([
            ("title", "Curso de Rust"),
            ("description", "Descrição inicial"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to("/courses");

    let course = Course::first_where(Course::title.eq("Curso de Rust"))
        .await?
        .expect("course was created");
    assert_eq!(course.description, "Descrição inicial");
    assert!(course.published);

    app.get("/courses")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses", 1)
        .equals("courses.0.title", "Curso de Rust");

    app.get(format!("/courses/{}/edit", course.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Edit")
        .equals("course.title", "Curso de Rust");

    app.put(format!("/courses/{}", course.id))
        .acting_as(&admin)
        .form([
            ("title", "Curso actualizado"),
            ("description", "Nova descrição"),
            ("published", "0"),
        ])
        .await
        .assert_redirect_to("/courses");

    let course = Course::find_or_fail(course.id).await?;
    assert_eq!(course.title, "Curso actualizado");
    assert_eq!(course.description, "Nova descrição");
    assert!(!course.published);

    app.delete(format!("/courses/{}", course.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/courses");

    assert!(Course::find(course.id).await?.is_none());
    app.assert_database_empty("courses").await;

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_and_reorder_modules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let course = Course::factory().create().await?;

    for title in ["Primeiro", "Segundo", "Terceiro"] {
        app.post(format!("/courses/{}/modules", course.id))
            .acting_as(&admin)
            .form([("title", title)])
            .await
            .assert_redirect_to(format!("/courses/{}/modules", course.id));
    }

    let modules = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::id.asc())
        .get()
        .await?;
    assert_eq!(modules.len(), 3);
    let ids: Vec<u64> = modules.iter().map(|module| module.id).collect();
    let reordered = [ids[2], ids[0], ids[1]];

    app.put(format!("/courses/{}/modules/reorder", course.id))
        .acting_as(&admin)
        .json(json!({ "ids": reordered }))
        .await
        .assert_redirect_to(format!("/courses/{}/modules", course.id));

    let modules = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::position.asc())
        .get()
        .await?;
    let ordered_ids: Vec<u64> = modules.iter().map(|module| module.id).collect();
    assert_eq!(ordered_ids, reordered);

    app.put(format!("/courses/{}/modules/reorder", course.id))
        .acting_as(&admin)
        .json(json!({ "ids": [ids[0]] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["ids"]);

    let module_id = reordered[0];
    app.get(format!("/modules/{module_id}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("modules/Edit");

    app.put(format!("/modules/{module_id}"))
        .acting_as(&admin)
        .form([("title", "Renomeado")])
        .await
        .assert_redirect_to(format!("/courses/{}/modules", course.id));

    let module = Module::find_or_fail(module_id).await?;
    assert_eq!(module.title, "Renomeado");

    app.delete(format!("/modules/{module_id}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/courses/{}/modules", course.id));

    assert!(Module::find(module_id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_can_manage_and_reorder_lessons(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let course = Course::factory().create().await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo"
    })
    .await?;

    for title in ["Aula A", "Aula B", "Aula C"] {
        app.post(format!("/modules/{}/lessons", module.id))
            .acting_as(&admin)
            .form([("title", title), ("published", "1")])
            .await
            .assert_redirect_to(format!("/modules/{}/lessons", module.id));
    }

    let lessons = Lesson::query()
        .filter(Lesson::module_id.eq(module.id))
        .order_by(Lesson::id.asc())
        .get()
        .await?;
    assert_eq!(lessons.len(), 3);
    let ids: Vec<u64> = lessons.iter().map(|lesson| lesson.id).collect();
    let reordered = [ids[1], ids[2], ids[0]];

    app.put(format!("/modules/{}/lessons/reorder", module.id))
        .acting_as(&admin)
        .json(json!({ "ids": reordered }))
        .await
        .assert_redirect_to(format!("/modules/{}/lessons", module.id));

    let lessons = Lesson::query()
        .filter(Lesson::module_id.eq(module.id))
        .order_by(Lesson::position.asc())
        .get()
        .await?;
    let ordered_ids: Vec<u64> = lessons.iter().map(|lesson| lesson.id).collect();
    assert_eq!(ordered_ids, reordered);

    app.put(format!("/modules/{}/lessons/reorder", module.id))
        .acting_as(&admin)
        .json(json!({ "ids": [] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["ids"]);

    let lesson_id = reordered[0];
    app.get(format!("/lessons/{lesson_id}/edit"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("lessons/Edit");

    app.put(format!("/lessons/{lesson_id}"))
        .acting_as(&admin)
        .form([
            ("title", "Aula actualizada"),
            ("description", "Nova descrição"),
            ("published", "1"),
        ])
        .await
        .assert_redirect_to(format!("/modules/{}/lessons", module.id));

    let lesson = Lesson::find_or_fail(lesson_id).await?;
    assert_eq!(lesson.title, "Aula actualizada");
    assert_eq!(lesson.description, "Nova descrição");

    app.delete(format!("/lessons/{lesson_id}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/modules/{}/lessons", module.id));

    assert!(Lesson::find(lesson_id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn drafts_are_hidden_from_students(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    let draft = Course::factory().create().await?;
    let published = Course::factory().published().create().await?;
    let module = create!(Module {
        course: &published,
        title: "Módulo"
    })
    .await?;
    let visible = create!(Lesson {
        module: &module,
        title: "Aula visível",
        published: true,
    })
    .await?;
    create!(Lesson {
        module: &module,
        title: "Aula em rascunho",
        published: false,
    })
    .await?;

    app.get("/courses")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses.data", 1)
        .equals("courses.data.0.id", published.id);

    app.get(format!("/courses/{}", draft.id))
        .acting_as(&student)
        .await
        .assert_not_found();

    app.get(format!("/courses/{}", published.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Show")
        .equals("course.id", published.id)
        .has_count("course.modules", 1)
        .has_count("course.modules.0.lessons", 1)
        .equals("course.modules.0.lessons.0.id", visible.id);

    app.get("/courses")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Index")
        .has_count("courses", 2);

    app.get(format!("/courses/{}", draft.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Show")
        .equals("course.id", draft.id);

    Ok(())
}
