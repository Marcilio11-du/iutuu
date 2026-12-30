use laravel::db::{self, col, values};
use laravel::validation::invalid;

use crate::models::{Lesson, Module};

pub async fn reorder_modules(course_id: u64, ids: &[u64]) -> laravel::Result<()> {
    let current: Vec<u64> = Module::query()
        .filter(Module::course_id.eq(course_id))
        .pluck(Module::id)
        .await?;

    let mut expected = current;
    expected.sort_unstable();
    let mut given = ids.to_vec();
    given.sort_unstable();

    if expected != given {
        invalid!(ids => "A ordem enviada não corresponde aos módulos do curso.");
    }

    db::transaction(async |_| {
        for (position, id) in ids.iter().enumerate() {
            db::table("modules")
                .filter(col("id").eq(*id as i64))
                .update(values! { position: position as i32 })
                .await?;
        }

        Ok(())
    })
    .await
}

pub async fn reorder_lessons(module_id: u64, ids: &[u64]) -> laravel::Result<()> {
    let current: Vec<u64> = Lesson::query()
        .filter(Lesson::module_id.eq(module_id))
        .pluck(Lesson::id)
        .await?;

    let mut expected = current;
    expected.sort_unstable();
    let mut given = ids.to_vec();
    given.sort_unstable();

    if expected != given {
        invalid!(ids => "A ordem enviada não corresponde às aulas do módulo.");
    }

    db::transaction(async |_| {
        for (position, id) in ids.iter().enumerate() {
            db::table("lessons")
                .filter(col("id").eq(*id as i64))
                .update(values! { position: position as i32 })
                .await?;
        }

        Ok(())
    })
    .await
}
