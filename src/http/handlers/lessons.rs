use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Lesson, LessonPolicy, Module, ModulePolicy, User};

pub async fn index(Authenticated(user): Authenticated<User>, module: Module) -> laravel::Result<Page> {
    user.authorize(LessonPolicy::view_any, ()).await?;

    let lessons = Lesson::query()
        .filter(Lesson::module_id.eq(module.id))
        .order_by(Lesson::position.asc())
        .order_by(Lesson::id.asc())
        .get()
        .await?;

    Ok(inertia::render("lessons/Index", props! { module, lessons }))
}

pub async fn create(Authenticated(user): Authenticated<User>, module: Module) -> laravel::Result<Page> {
    user.authorize(LessonPolicy::create, ()).await?;

    Ok(inertia::render("lessons/Create", props! { module }))
}

#[laravel::input]
#[validate(authorize(LessonPolicy::create))]
pub struct NewLesson {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(5000))]
    pub description: String,
    #[serde(default)]
    pub published: bool,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    module: Module,
    Valid(form): Valid<NewLesson>,
) -> laravel::Result<Redirect> {
    user.authorize(LessonPolicy::create, ()).await?;

    let last: Option<i32> = Lesson::query()
        .filter(Lesson::module_id.eq(module.id))
        .order_by(Lesson::position.desc())
        .value(Lesson::position)
        .await?;
    let position = last.unwrap_or(-1) + 1;

    create!(Lesson {
        module: &module,
        title: form.title.trim(),
        description: form.description.trim(),
        position: position,
        published: form.published,
    })
    .await?;

    Ok(Redirect::to(format!("/modules/{}/lessons", module.id)))
}

pub async fn edit(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Page> {
    user.authorize(LessonPolicy::update, &lesson).await?;

    Ok(inertia::render("lessons/Edit", props! { lesson }))
}

#[laravel::input]
#[validate(authorize(LessonPolicy::update, route("lesson")))]
pub struct UpdateLesson {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(5000))]
    pub description: String,
    #[serde(default)]
    pub published: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut lesson: Lesson,
    Valid(form): Valid<UpdateLesson>,
) -> laravel::Result<Redirect> {
    user.authorize(LessonPolicy::update, &lesson).await?;

    let module_id = lesson.module_id;
    update!(lesson {
        title: form.title.trim(),
        description: form.description.trim(),
        published: form.published,
    })
    .await?;

    Ok(Redirect::to(format!("/modules/{module_id}/lessons")))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Redirect> {
    user.authorize(LessonPolicy::delete, &lesson).await?;

    let module_id = lesson.module_id;
    lesson.delete().await?;

    Ok(Redirect::to(format!("/modules/{module_id}/lessons")))
}

#[laravel::input]
#[validate(authorize(ModulePolicy::update, route("module")))]
pub struct ReorderLessons {
    #[serde(default)]
    pub ids: Vec<u64>,
}

pub async fn reorder(
    Authenticated(user): Authenticated<User>,
    module: Module,
    Valid(form): Valid<ReorderLessons>,
) -> laravel::Result<Redirect> {
    user.authorize(ModulePolicy::update, &module).await?;

    crate::actions::content::reorder_lessons(module.id, &form.ids).await?;

    Ok(Redirect::to(format!("/modules/{}/lessons", module.id)))
}
