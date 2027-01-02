use app::models::{Course, Lesson, Module, Role, User};
use laravel::testing::prelude::*;

fn app_in_environment(environment: &str) -> Application {
    laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_ENV", environment)
        .create()
}

fn app_in_staging() -> Application {
    app_in_environment("staging")
}

fn app_in_production() -> Application {
    app_in_environment("production")
}

#[laravel::test]
async fn development_seeder_populates_the_local_database(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let admin = User::first_where(User::email.eq("admin@iutuu.test"))
        .await?
        .expect("admin was seeded");
    assert_eq!(admin.name, "Administrador");
    assert_eq!(admin.role, Role::Admin);
    assert!(admin.active);

    let student = User::first_where(User::email.eq("aluno@iutuu.test"))
        .await?
        .expect("student was seeded");
    assert_eq!(student.name, "Aluno");
    assert_eq!(student.role, Role::Student);
    assert!(student.active);

    let course = Course::first_where(Course::title.eq("Curso de exemplo"))
        .await?
        .expect("course was seeded");
    assert!(course.published);

    let modules = Module::query().filter(Module::course_id.eq(course.id)).get().await?;
    assert_eq!(modules.len(), 1);

    let lessons = Lesson::query()
        .filter(Lesson::module_id.eq(modules[0].id))
        .get()
        .await?;
    assert_eq!(lessons.len(), 2);
    assert!(lessons.iter().all(|lesson| lesson.published));

    app.seed(app::seeders::database).await;
    app.assert_database_count("users", 2).await;
    app.assert_database_count("courses", 1).await;
    app.assert_database_count("modules", 1).await;
    app.assert_database_count("lessons", 2).await;

    Ok(())
}

#[laravel::test(app = app_in_staging)]
async fn development_seeder_never_runs_in_staging(_app: Application) -> laravel::Result<()> {
    let error = app::seeders::database()
        .await
        .expect_err("the seeder must refuse to run in staging");
    assert!(error.to_string().contains("local ou testing"));

    Ok(())
}

#[laravel::test(app = app_in_production)]
async fn development_seeder_never_runs_in_production(_app: Application) -> laravel::Result<()> {
    let error = app::seeders::database()
        .await
        .expect_err("the seeder must refuse to run in production");
    assert!(error.to_string().contains("local ou testing"));

    Ok(())
}
