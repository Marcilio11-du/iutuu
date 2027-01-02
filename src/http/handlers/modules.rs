use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Course, CoursePolicy, Module, ModulePolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Page> {
    user.authorize(ModulePolicy::view_any, ()).await?;

    let modules = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::position.asc())
        .order_by(Module::id.asc())
        .get()
        .await?;

    Ok(inertia::render("modules/Index", props! { course, modules }))
}

pub async fn create(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Page> {
    user.authorize(ModulePolicy::create, ()).await?;

    Ok(inertia::render("modules/Create", props! { course }))
}

#[laravel::input]
#[validate(authorize(ModulePolicy::create))]
pub struct NewModule {
    #[validate(required, max_length(255))]
    pub title: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    course: Course,
    Valid(form): Valid<NewModule>,
) -> laravel::Result<Redirect> {
    user.authorize(ModulePolicy::create, ()).await?;

    let last: Option<i32> = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::position.desc())
        .value(Module::position)
        .await?;
    let position = last.unwrap_or(-1) + 1;

    create!(Module {
        course: &course,
        title: form.title.trim(),
        position: position,
    })
    .await?;

    Ok(Redirect::to(format!("/courses/{}/modules", course.id)))
}

pub async fn edit(Authenticated(user): Authenticated<User>, module: Module) -> laravel::Result<Page> {
    user.authorize(ModulePolicy::update, &module).await?;

    Ok(inertia::render("modules/Edit", props! { module }))
}

#[laravel::input]
#[validate(authorize(ModulePolicy::update, route("module")))]
pub struct UpdateModule {
    #[validate(required, max_length(255))]
    pub title: String,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut module: Module,
    Valid(form): Valid<UpdateModule>,
) -> laravel::Result<Redirect> {
    user.authorize(ModulePolicy::update, &module).await?;

    let course_id = module.course_id;
    update!(module {
        title: form.title.trim()
    })
    .await?;

    Ok(Redirect::to(format!("/courses/{course_id}/modules")))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, module: Module) -> laravel::Result<Redirect> {
    user.authorize(ModulePolicy::delete, &module).await?;

    let course_id = module.course_id;
    module.delete().await?;

    Ok(Redirect::to(format!("/courses/{course_id}/modules")))
}

#[laravel::input]
#[validate(authorize(CoursePolicy::update, route("course")))]
pub struct ReorderModules {
    #[serde(default)]
    pub ids: Vec<u64>,
}

pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    course: Course,
    Valid(form): Valid<ReorderModules>,
) -> laravel::Result<Redirect> {
    user.authorize(CoursePolicy::update, &course).await?;

    crate::actions::content::reorder_modules(course.id, &form.ids).await?;

    Ok(Redirect::to(format!("/courses/{}/modules", course.id)))
}
