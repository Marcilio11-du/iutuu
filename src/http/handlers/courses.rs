use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Serialize;

use crate::actions::activity;
use crate::models::{Course, CoursePolicy, Lesson, LessonProgress, Module, Rating, Role, User};

#[laravel::query]
pub struct CourseFilters {
    #[default]
    #[validate(max_length(100))]
    pub q: String,
    pub state: Option<String>,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Default)]
struct CourseStats {
    lessons_count: usize,
    duration_seconds: i64,
    completed: usize,
    started: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CourseCard {
    id: u64,
    title: String,
    summary: String,
    area: String,
    cover_url: Option<String>,
    lessons_count: usize,
    duration_seconds: i64,
    progress_percent: i64,
}

async fn course_stats(user_id: u64, courses: &[Course]) -> laravel::Result<HashMap<u64, CourseStats>> {
    let course_ids: Vec<u64> = courses.iter().map(|course| course.id).collect();
    let modules = if course_ids.is_empty() {
        Vec::new()
    } else {
        Module::query()
            .filter(Module::course_id.is_in(course_ids))
            .get()
            .await?
    };

    let module_course: HashMap<u64, u64> = modules.iter().map(|module| (module.id, module.course_id)).collect();
    let module_ids: Vec<u64> = modules.iter().map(|module| module.id).collect();
    let lessons = if module_ids.is_empty() {
        Vec::new()
    } else {
        Lesson::query()
            .filter(Lesson::module_id.is_in(module_ids) & Lesson::published.eq(true))
            .get()
            .await?
    };
    let lesson_ids: Vec<u64> = lessons.iter().map(|lesson| lesson.id).collect();
    let progress = if lesson_ids.is_empty() {
        Vec::new()
    } else {
        LessonProgress::query()
            .filter(LessonProgress::user_id.eq(user_id) & LessonProgress::lesson_id.is_in(lesson_ids))
            .get()
            .await?
    };
    let progress_by_lesson: HashMap<u64, LessonProgress> = progress
        .into_iter()
        .map(|progress| (progress.lesson_id, progress))
        .collect();

    let mut stats: HashMap<u64, CourseStats> = courses
        .iter()
        .map(|course| (course.id, CourseStats::default()))
        .collect();

    for lesson in lessons {
        let Some(course_id) = module_course.get(&lesson.module_id) else {
            continue;
        };
        let entry = stats.entry(*course_id).or_default();
        entry.lessons_count += 1;
        entry.duration_seconds += lesson.duration_seconds;
        if let Some(progress) = progress_by_lesson.get(&lesson.id) {
            if progress.completed {
                entry.completed += 1;
            }
            if progress.completed || progress.position_seconds > 0 {
                entry.started += 1;
            }
        }
    }

    Ok(stats)
}

async fn continue_watching(user_id: u64) -> laravel::Result<serde_json::Value> {
    let progresses = LessonProgress::query()
        .filter(LessonProgress::user_id.eq(user_id))
        .order_by(LessonProgress::updated_at.desc())
        .order_by(LessonProgress::id.desc())
        .get()
        .await?;
    if progresses.is_empty() {
        return Ok(serde_json::Value::Null);
    }

    let lesson_ids: Vec<u64> = progresses.iter().map(|progress| progress.lesson_id).collect();
    let lessons: HashMap<u64, Lesson> = Lesson::query()
        .filter(Lesson::id.is_in(lesson_ids) & Lesson::published.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|lesson| (lesson.id, lesson))
        .collect();
    let module_ids: Vec<u64> = lessons.values().map(|lesson| lesson.module_id).collect();
    let modules: HashMap<u64, Module> = Module::query()
        .filter(Module::id.is_in(module_ids))
        .get()
        .await?
        .into_iter()
        .map(|module| (module.id, module))
        .collect();
    let course_ids: Vec<u64> = modules.values().map(|module| module.course_id).collect();
    let courses: HashMap<u64, Course> = Course::query()
        .filter(Course::id.is_in(course_ids) & Course::published.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|course| (course.id, course))
        .collect();

    for progress in progresses {
        let Some(lesson) = lessons.get(&progress.lesson_id) else {
            continue;
        };
        let Some(module) = modules.get(&lesson.module_id) else {
            continue;
        };
        let Some(course) = courses.get(&module.course_id) else {
            continue;
        };

        return Ok(serde_json::json!({
            "lesson": {
                "id": lesson.id,
                "title": lesson.title,
            },
            "course": {
                "id": course.id,
                "title": course.title,
            },
            "moduleTitle": module.title,
            "positionSeconds": progress.position_seconds,
            "durationSeconds": lesson.duration_seconds,
        }));
    }

    Ok(serde_json::Value::Null)
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CourseFilters>,
) -> laravel::Result<Page> {
    if user.role == Role::Admin {
        user.authorize(CoursePolicy::view_any, ()).await?;

        let courses = Course::query()
            .order_by(Course::title.asc())
            .order_by(Course::id.asc())
            .get()
            .await?;

        return Ok(inertia::render("courses/Index", props! { courses }));
    }

    let search = filters.q.trim();
    let mut query = Course::query()
        .filter(Course::published.eq(true))
        .order_by(Course::title.asc())
        .order_by(Course::id.asc());
    if !search.is_empty() {
        query = query.filter(Course::title.contains(search));
    }
    let courses = query.get().await?;
    let stats = course_stats(user.id, &courses).await?;

    let state = match filters.state.as_deref() {
        Some("in_progress") => "in_progress",
        Some("done") => "done",
        _ => "all",
    };
    let courses: Vec<Course> = courses
        .into_iter()
        .filter(|course| {
            let stat = stats.get(&course.id);
            match state {
                "in_progress" => stat.is_some_and(|stat| stat.started > 0 && stat.completed < stat.lessons_count),
                "done" => stat.is_some_and(|stat| stat.lessons_count > 0 && stat.completed == stat.lessons_count),
                _ => true,
            }
        })
        .collect();

    let cards: Vec<CourseCard> = courses
        .into_iter()
        .map(|course| {
            let stat = stats.get(&course.id);
            let lessons_count = stat.map_or(0, |stat| stat.lessons_count);
            let completed = stat.map_or(0, |stat| stat.completed);
            let progress_percent = if lessons_count == 0 {
                0
            } else {
                (completed as i64 * 100) / lessons_count as i64
            };
            CourseCard {
                id: course.id,
                title: course.title,
                summary: course.description,
                area: course.area,
                cover_url: None,
                lessons_count,
                duration_seconds: stat.map_or(0, |stat| stat.duration_seconds),
                progress_percent,
            }
        })
        .collect();

    let total = cards.len() as u64;
    let per_page = 15_u64;
    let page = u64::from(filters.page).max(1);
    let offset = usize::try_from((page - 1).saturating_mul(per_page)).unwrap_or(usize::MAX);
    let items = cards.into_iter().skip(offset).take(per_page as usize).collect();
    let courses = Paginator::new(items, total, per_page, page).with_query_string();
    let continue_watching = continue_watching(user.id).await?;
    let summary = activity::summary(user.id).await?;

    Ok(inertia::render(
        "courses/Index",
        props! {
            courses => courses,
            filters => serde_json::json!({
                "q": search,
                "state": state,
            }),
            continueWatching => continue_watching,
            streak => summary.streak,
            activity => summary.activity,
        },
    ))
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

    let lesson_ids: Vec<u64> = lessons.iter().map(|lesson| lesson.id).collect();
    let progress = if lesson_ids.is_empty() {
        Vec::new()
    } else {
        LessonProgress::query()
            .filter(LessonProgress::user_id.eq(user.id) & LessonProgress::lesson_id.is_in(lesson_ids))
            .get()
            .await?
    };
    let progress_by_lesson: HashMap<u64, LessonProgress> = progress
        .into_iter()
        .map(|progress| (progress.lesson_id, progress))
        .collect();

    let mut lessons_by_module: HashMap<u64, Vec<&Lesson>> = HashMap::new();
    for lesson in &lessons {
        lessons_by_module.entry(lesson.module_id).or_default().push(lesson);
    }

    let mut percent = 0;
    if !lessons.is_empty() {
        let completed = lessons
            .iter()
            .filter(|lesson| progress_by_lesson.get(&lesson.id).is_some_and(|p| p.completed))
            .count();
        percent = (completed as i64 * 100) / lessons.len() as i64;
    }

    let mut next_lesson_id = None;
    for module in &modules {
        if let Some(module_lessons) = lessons_by_module.get(&module.id) {
            for lesson in module_lessons {
                let done = progress_by_lesson.get(&lesson.id).is_some_and(|p| p.completed);
                if !done {
                    next_lesson_id = Some(lesson.id);
                    break;
                }
            }
        }
        if next_lesson_id.is_some() {
            break;
        }
    }

    let modules: Vec<_> = modules
        .into_iter()
        .map(|module| {
            let lessons: Vec<_> = lessons_by_module
                .get(&module.id)
                .into_iter()
                .flatten()
                .map(|lesson| {
                    let progress = progress_by_lesson.get(&lesson.id);
                    let status = if progress.is_some_and(|p| p.completed) {
                        "done"
                    } else if progress.is_some_and(|p| p.position_seconds > 0) {
                        "in_progress"
                    } else {
                        "not_started"
                    };
                    serde_json::json!({
                        "id": lesson.id,
                        "title": lesson.title,
                        "description": lesson.description,
                        "durationSeconds": lesson.duration_seconds,
                        "status": status,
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

    let scores: Vec<i32> = Rating::query()
        .filter(Rating::course_id.eq(course.id))
        .pluck(Rating::score)
        .await?;
    let ratings_count = scores.len();
    let average_rating = if ratings_count == 0 {
        None
    } else {
        Some(scores.iter().map(|score| f64::from(*score)).sum::<f64>() / ratings_count as f64)
    };
    let my_rating = Rating::first_where(Rating::user_id.eq(user.id) & Rating::course_id.eq(course.id))
        .await?
        .map(|rating| rating.score);

    let course = serde_json::json!({
        "id": course.id,
        "title": course.title,
        "description": course.description,
        "area": course.area,
        "published": course.published,
        "progressPercent": percent,
        "averageRating": average_rating,
        "ratingsCount": ratings_count,
        "myRating": my_rating,
        "modules": modules,
    });

    Ok(inertia::render(
        "courses/Show",
        props! {
            course => course,
            nextLessonId => next_lesson_id,
        },
    ))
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
    #[validate(max_length(100))]
    pub area: String,
    #[serde(default)]
    pub published: bool,
}

pub async fn store(Valid(form): Valid<NewCourse>) -> laravel::Result<Redirect> {
    create!(Course {
        title: form.title.trim(),
        description: form.description.trim(),
        area: form.area.trim(),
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
    #[validate(max_length(100))]
    pub area: String,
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
        area: form.area.trim(),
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
