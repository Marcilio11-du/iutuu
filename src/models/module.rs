use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Course, Lesson, Role, User};

#[model]
pub struct Module {
    pub id: u64,
    pub course_id: u64,
    pub title: String,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub course: BelongsTo<Course>,
    #[has_many]
    pub lessons: HasMany<Lesson>,
}

pub struct ModulePolicy;

#[policy]
impl ModulePolicy {
    pub fn view_any(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _module: &Module) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _module: &Module) -> bool {
        user.role == Role::Admin
    }
}

#[factory(Module)]
pub struct ModuleFactory;

impl ModuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Module> {
        create!(Module {
            course: Course::factory(),
            title: fake.sentence(),
        })
    }
}
