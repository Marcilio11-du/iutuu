use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/students").await.assert_redirect_to("/login");
    app.post("/students").await.assert_redirect_to("/login");
    app.post("/students/1/reactivations").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn students_cannot_manage_students(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let other = User::factory().student().create().await?;

    app.get("/students").acting_as(&student).await.assert_forbidden();
    app.get("/students/create").acting_as(&student).await.assert_forbidden();
    app.post("/students")
        .acting_as(&student)
        .form([
            ("name", "Nova"),
            ("email", "nova@example.com"),
            ("password", "password123"),
        ])
        .await
        .assert_forbidden();
    app.get(format!("/students/{}/edit", other.id))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.put(format!("/students/{}", other.id))
        .acting_as(&student)
        .form([("name", "Outra"), ("email", "outra@example.com")])
        .await
        .assert_forbidden();
    app.delete(format!("/students/{}", other.id))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.post(format!("/students/{}/reactivations", other.id))
        .acting_as(&student)
        .await
        .assert_forbidden();

    app.assert_database_count("users", 2).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_create_edit_and_search_students(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/students")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("students/Index")
        .has_count("students.data", 0);

    app.get("/students/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("students/Create");

    app.post("/students")
        .acting_as(&admin)
        .form([
            ("name", "Ana"),
            ("email", "Ana@Example.com"),
            ("password", "password123"),
        ])
        .await
        .assert_redirect_to("/students");

    let ana = User::first_where(User::email.eq("ana@example.com"))
        .await?
        .expect("student was created");
    assert_eq!(ana.name, "Ana");
    assert!(ana.active);

    app.post("/students")
        .acting_as(&admin)
        .form([
            ("name", "Bruno"),
            ("email", "bruno@example.com"),
            ("password", "password123"),
        ])
        .await
        .assert_redirect_to("/students");

    app.get("/students?q=ana")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("students/Index")
        .has_count("students.data", 1)
        .equals("students.data.0.email", "ana@example.com")
        .equals("filters.q", "ana");

    app.get(format!("/students/{}/edit", ana.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("students/Edit")
        .equals("student.email", "ana@example.com");

    app.put(format!("/students/{}", ana.id))
        .acting_as(&admin)
        .form([("name", "Ana Maria"), ("email", "ana@example.com")])
        .await
        .assert_redirect_to("/students");

    let ana = User::find_or_fail(ana.id).await?;
    assert_eq!(ana.name, "Ana Maria");
    assert_eq!(ana.email, "ana@example.com");

    Ok(())
}

#[laravel::test]
async fn students_are_paginated(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().student().count(16).create().await?;

    app.get("/students?page=2")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("students/Index")
        .equals("students.current_page", 2)
        .has_count("students.data", 1)
        .equals("students.total", 16);

    Ok(())
}

#[laravel::test]
async fn deactivating_a_student_ends_their_sessions(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    let login = app
        .post("/login")
        .form([("email", student.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&student);

    app.delete(format!("/students/{}", student.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/students");

    let student = User::find_or_fail(student.id).await?;
    assert!(!student.active);

    app.get("/")
        .with_cookies_from(&login)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login")
        .equals("flash.sessionRevoked", true);

    app.post("/login")
        .from("/login")
        .form([("email", student.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Esta conta está desactivada. Fala com o administrador.")]);

    Ok(())
}

#[laravel::test]
async fn admins_can_reactivate_deactivated_students(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;
    let other_admin = User::factory().admin().create().await?;

    app.delete(format!("/students/{}", student.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/students");

    let student = User::find_or_fail(student.id).await?;
    assert!(!student.active);

    app.post(format!("/students/{}/reactivations", student.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/students");

    let student = User::find_or_fail(student.id).await?;
    assert!(student.active);

    app.post(format!("/students/{}/reactivations", other_admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn reactivated_students_can_login_again_without_reviving_old_sessions(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    let old_login = app
        .post("/login")
        .form([("email", student.email.as_str()), ("password", "password")])
        .await;
    old_login.assert_redirect_to("/").assert_authenticated_as(&student);

    app.delete(format!("/students/{}", student.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/students");

    app.post(format!("/students/{}/reactivations", student.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/students");

    app.get("/")
        .with_cookies_from(&old_login)
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");

    app.post("/login")
        .from("/login")
        .form([("email", student.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&student);

    Ok(())
}
