use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::{Course, CoursePolicy, Lesson, Module, Role, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut query = Course::query().order_by(Course::title.asc()).order_by(Course::id.asc());

    if user.role == Role::Admin {
        user.authorize(CoursePolicy::view_any, ()).await?;
    } else {
        query = query.filter(Course::published.eq(true));
    }

    let courses = query.get().await?;

    Ok(inertia::render("courses/Index", props! { courses }))
}

pub async fn show(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Page> {
    user.authorize(CoursePolicy::view, &course).await?;

    let modules: Vec<Module> = Module::query()
        .filter(Module::course_id.eq(course.id))
        .order_by(Module::position.asc())
        .order_by(Module::id.asc())
        .get()
        .await?;

    let module_ids: Vec<u64> = modules.iter().map(|module| module.id).collect();
    let lessons = if module_ids.is_empty() {
        Vec::new()
    } else {
        let mut query = Lesson::query()
            .filter(Lesson::module_id.is_in(module_ids))
            .order_by(Lesson::position.asc())
            .order_by(Lesson::id.asc());
        if user.role != Role::Admin {
            query = query.filter(Lesson::published.eq(true));
        }
        query.get().await?
    };

    let mut lessons_by_module: HashMap<u64, Vec<&Lesson>> = HashMap::new();
    for lesson in &lessons {
        lessons_by_module.entry(lesson.module_id).or_default().push(lesson);
    }

    let modules: Vec<_> = modules
        .into_iter()
        .map(|module| {
            let lessons: Vec<_> = lessons_by_module
                .get(&module.id)
                .into_iter()
                .flatten()
                .map(|lesson| {
                    serde_json::json!({
                        "id": lesson.id,
                        "title": lesson.title,
                        "description": lesson.description,
                        "durationSeconds": lesson.duration_seconds,
                    })
                })
                .collect();

            serde_json::json!({
                "id": module.id,
                "title": module.title,
                "lessons": lessons,
            })
        })
        .collect();

    let course = serde_json::json!({
        "id": course.id,
        "title": course.title,
        "description": course.description,
        "published": course.published,
        "modules": modules,
    });

    Ok(inertia::render("courses/Show", props! { course }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(CoursePolicy::create, ()).await?;

    Ok(inertia::render("courses/Create", props! {}))
}

#[laravel::input]
#[validate(authorize(CoursePolicy::create))]
pub struct NewCourse {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(5000))]
    pub description: String,
    #[serde(default)]
    pub published: bool,
}

pub async fn store(Valid(form): Valid<NewCourse>) -> laravel::Result<Redirect> {
    create!(Course {
        title: form.title.trim(),
        description: form.description.trim(),
        published: form.published,
    })
    .await?;

    Ok(Redirect::to("/courses"))
}

pub async fn edit(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Page> {
    user.authorize(CoursePolicy::update, &course).await?;

    Ok(inertia::render("courses/Edit", props! { course }))
}

#[laravel::input]
#[validate(authorize(CoursePolicy::update, route("course")))]
pub struct UpdateCourse {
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
    mut course: Course,
    Valid(form): Valid<UpdateCourse>,
) -> laravel::Result<Redirect> {
    user.authorize(CoursePolicy::update, &course).await?;

    update!(course {
        title: form.title.trim(),
        description: form.description.trim(),
        published: form.published,
    })
    .await?;

    Ok(Redirect::to("/courses"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Redirect> {
    user.authorize(CoursePolicy::delete, &course).await?;

    course.delete().await?;

    Ok(Redirect::to("/courses"))
}
