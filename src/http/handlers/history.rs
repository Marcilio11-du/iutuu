use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::activity;
use crate::models::{Course, Lesson, LessonProgress, Module, Role, User};

#[laravel::query]
pub struct HistoryFilters {
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
struct Summary {
    hours: i64,
    lessons: usize,
    courses: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TimelineItem {
    date: Timestamp,
    kind: &'static str,
    title: String,
    course_title: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<HistoryFilters>,
) -> laravel::Result<Page> {
    let progress = LessonProgress::query()
        .filter(LessonProgress::user_id.eq(user.id))
        .get()
        .await?;

    let progress_lesson_ids: Vec<u64> = progress.iter().map(|row| row.lesson_id).collect();
    let progress_lessons = if progress_lesson_ids.is_empty() {
        Vec::new()
    } else {
        Lesson::query()
            .filter(Lesson::id.is_in(progress_lesson_ids))
            .get()
            .await?
    };
    let module_ids: Vec<u64> = progress_lessons.iter().map(|lesson| lesson.module_id).collect();
    let modules = if module_ids.is_empty() {
        Vec::new()
    } else {
        Module::query().filter(Module::id.is_in(module_ids)).get().await?
    };
    let course_ids: Vec<u64> = modules.iter().map(|module| module.course_id).collect();
    let courses = if course_ids.is_empty() {
        Vec::new()
    } else {
        Course::query()
            .filter(Course::id.is_in(course_ids.clone()))
            .get()
            .await?
    };

    let all_modules = if course_ids.is_empty() {
        Vec::new()
    } else {
        Module::query()
            .filter(Module::course_id.is_in(course_ids))
            .get()
            .await?
    };
    let all_module_ids: Vec<u64> = all_modules.iter().map(|module| module.id).collect();
    let mut all_lessons_query = Lesson::query();
    if user.role != Role::Admin {
        all_lessons_query = all_lessons_query.filter(Lesson::published.eq(true));
    }
    let all_lessons = if all_module_ids.is_empty() {
        Vec::new()
    } else {
        all_lessons_query
            .filter(Lesson::module_id.is_in(all_module_ids))
            .get()
            .await?
    };

    let modules_by_id: HashMap<u64, &Module> = all_modules.iter().map(|module| (module.id, module)).collect();
    let courses_by_id: HashMap<u64, &Course> = courses.iter().map(|course| (course.id, course)).collect();
    let lessons_by_id: HashMap<u64, &Lesson> = all_lessons.iter().map(|lesson| (lesson.id, lesson)).collect();

    let mut total_lessons_by_course: HashMap<u64, usize> = HashMap::new();
    for lesson in &all_lessons {
        let Some(module) = modules_by_id.get(&lesson.module_id) else {
            continue;
        };
        let Some(course) = courses_by_id.get(&module.course_id) else {
            continue;
        };
        if user.role != Role::Admin && !course.published {
            continue;
        }
        *total_lessons_by_course.entry(course.id).or_default() += 1;
    }

    let mut timeline = Vec::new();
    let mut total_seconds = 0_i64;
    let mut lessons_viewed = 0_usize;
    let mut completed_by_course: HashMap<u64, HashSet<u64>> = HashMap::new();
    let mut latest_completion: HashMap<u64, Timestamp> = HashMap::new();

    for row in &progress {
        let Some(lesson) = lessons_by_id.get(&row.lesson_id) else {
            continue;
        };
        let Some(module) = modules_by_id.get(&lesson.module_id) else {
            continue;
        };
        let Some(course) = courses_by_id.get(&module.course_id) else {
            continue;
        };
        if user.role != Role::Admin && !course.published {
            continue;
        }

        total_seconds += row.position_seconds.max(0);
        lessons_viewed += 1;

        let date = if row.completed {
            row.completed_at.unwrap_or(row.updated_at)
        } else {
            row.updated_at
        };
        timeline.push(TimelineItem {
            date,
            kind: "lesson",
            title: lesson.title.clone(),
            course_title: Some(course.title.clone()),
        });

        if row.completed {
            completed_by_course.entry(course.id).or_default().insert(lesson.id);
            latest_completion
                .entry(course.id)
                .and_modify(|latest| *latest = (*latest).max(date))
                .or_insert(date);
        }
    }

    let mut courses_completed = 0_usize;
    for course in &courses {
        if user.role != Role::Admin && !course.published {
            continue;
        }
        let total = total_lessons_by_course.get(&course.id).copied().unwrap_or(0);
        let completed = completed_by_course.get(&course.id).map_or(0, HashSet::len);
        if total > 0 && completed == total {
            let Some(date) = latest_completion.get(&course.id).copied() else {
                continue;
            };
            courses_completed += 1;
            timeline.push(TimelineItem {
                date,
                kind: "course",
                title: course.title.clone(),
                course_title: Some(course.title.clone()),
            });
        }
    }

    timeline.sort_by(|left, right| {
        right
            .date
            .cmp(&left.date)
            .then_with(|| left.kind.cmp(right.kind))
            .then_with(|| left.title.cmp(&right.title))
    });

    let total = timeline.len() as u64;
    let per_page = 15_u64;
    let page = u64::from(filters.page).max(1);
    let offset = usize::try_from((page - 1).saturating_mul(per_page)).unwrap_or(usize::MAX);
    let items = timeline.into_iter().skip(offset).take(per_page as usize).collect();
    let timeline = Paginator::new(items, total, per_page, page).with_query_string();

    let activity = activity::summary(user.id).await?.activity;

    Ok(inertia::render(
        "history/Index",
        props! {
            summary => Summary {
                hours: total_seconds / 3600,
                lessons: lessons_viewed,
                courses: courses_completed,
            },
            activity => activity,
            timeline => timeline,
        },
    ))
}
