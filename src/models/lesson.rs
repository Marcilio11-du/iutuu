use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Module, Role, User};

#[model]
pub struct Lesson {
    pub id: u64,
    pub module_id: u64,
    pub title: String,
    #[default]
    pub description: String,
    #[default]
    pub position: i32,
    #[default]
    pub published: bool,
    pub video_key: Option<String>,
    pub playlist_key: Option<String>,
    pub captions_key: Option<String>,
    #[default]
    pub duration_seconds: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub module: BelongsTo<Module>,
}

pub struct LessonPolicy;

#[policy]
impl LessonPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn view(user: &User, lesson: &Lesson) -> Access {
        if user.role == Role::Admin || lesson.published {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _lesson: &Lesson) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _lesson: &Lesson) -> bool {
        user.role == Role::Admin
    }
}

#[factory(Lesson)]
pub struct LessonFactory;

impl LessonFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Lesson> {
        create!(Lesson {
            module: Module::factory(),
            title: fake.sentence(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|lesson, _| lesson.published(true))
    }
}
