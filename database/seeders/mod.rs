use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::{FoundOrCreated, create};

use crate::models::{Course, Lesson, Module, User};

const ADMIN_EMAIL: &str = "admin@iutuu.test";
const STUDENT_EMAIL: &str = "aluno@iutuu.test";
const COURSE_TITLE: &str = "Curso de exemplo";

fn seed_allowed(environment: &Environment) -> bool {
    matches!(environment, Environment::Local | Environment::Testing)
}

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !seed_allowed(&laravel::config().app.env) {
        return Err(laravel::Error::msg("os dados de exemplo só correm em local ou testing"));
    }

    User::first_or_create(
        User::email.eq(ADMIN_EMAIL),
        create!(User::factory().admin() {
            name: "Administrador",
            email: ADMIN_EMAIL,
            password: "password",
        }),
    )
    .await?;

    User::first_or_create(
        User::email.eq(STUDENT_EMAIL),
        create!(User::factory().student() {
            name: "Aluno",
            email: STUDENT_EMAIL,
            password: "password",
        }),
    )
    .await?;

    let course = Course::first_or_create(
        Course::title.eq(COURSE_TITLE),
        create!(Course {
            description: "Curso de exemplo para desenvolvimento local.",
            published: true,
            ..
        }),
    )
    .found_or_created()
    .await?;

    if let FoundOrCreated::Created(course) = course {
        let module = create!(Module {
            course: &course,
            title: "Introdução",
            position: 0,
        })
        .await?;

        create!(Lesson {
            module: &module,
            title: "Primeira aula",
            description: "Bem-vindo ao curso de exemplo.",
            position: 0,
            published: true,
            duration_seconds: 120,
        })
        .await?;

        create!(Lesson {
            module: &module,
            title: "Segunda aula",
            description: "Continuação da primeira aula.",
            position: 1,
            published: true,
            duration_seconds: 180,
        })
        .await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::seed_allowed;
    use laravel::config::app::Environment;

    #[test]
    fn seeder_is_only_allowed_in_local_and_testing() {
        assert!(seed_allowed(&Environment::Local));
        assert!(seed_allowed(&Environment::Testing));
        assert!(!seed_allowed(&Environment::Staging));
        assert!(!seed_allowed(&Environment::Production));
        assert!(!seed_allowed(&Environment::Other("preview".to_owned())));
    }
}
