use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Module, Role, User};

#[model]
pub struct Course {
    pub id: u64,
    pub title: String,
    #[default]
    pub description: String,
    #[default]
    pub area: String,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub modules: HasMany<Module>,
}

pub struct CoursePolicy;

#[policy]
impl CoursePolicy {
    pub fn view_any(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn view(user: &User, course: &Course) -> Access {
        if user.role == Role::Admin || course.published {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn create(user: &User) -> bool {
        user.role == Role::Admin
    }

    pub fn update(user: &User, _course: &Course) -> bool {
        user.role == Role::Admin
    }

    pub fn delete(user: &User, _course: &Course) -> bool {
        user.role == Role::Admin
    }
}

#[factory(Course)]
pub struct CourseFactory;

impl CourseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Course> {
        create!(Course {
            title: fake.sentence(),
            description: fake.paragraph(),
        })
    }

    pub fn published(self) -> Self {
        self.state(|course, _| course.published(true))
    }

    pub fn in_area(self, area: &'static str) -> Self {
        self.state(move |course, _| course.area(area))
    }
}
