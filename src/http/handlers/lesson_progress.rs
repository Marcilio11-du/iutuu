use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Serialize;

use crate::models::{Course, CoursePolicy, Lesson, LessonProgress, Module, User};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressResponse {
    lesson_id: u64,
    position_seconds: i64,
    completed: bool,
    course_percent: i64,
}

async fn course_for_lesson(lesson: &Lesson) -> laravel::Result<Course> {
    let module = Module::find_or_fail(lesson.module_id).await?;
    Course::find_or_fail(module.course_id).await
}

async fn course_percent(user_id: u64, course_id: u64) -> laravel::Result<i64> {
    let module_ids: Vec<u64> = Module::query()
        .filter(Module::course_id.eq(course_id))
        .pluck(Module::id)
        .await?;

    if module_ids.is_empty() {
        return Ok(0);
    }

    let lesson_ids: Vec<u64> = Lesson::query()
        .filter(Lesson::module_id.is_in(module_ids))
        .pluck(Lesson::id)
        .await?;

    let Some(total) = i64::try_from(lesson_ids.len()).ok().filter(|total| *total > 0) else {
        return Ok(0);
    };

    let completed = LessonProgress::query()
        .filter(
            LessonProgress::user_id.eq(user_id)
                & LessonProgress::completed.eq(true)
                & LessonProgress::lesson_id.is_in(lesson_ids),
        )
        .count()
        .await?;

    Ok((completed as i64 * 100) / total)
}

pub async fn show(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Json<ProgressResponse>> {
    let course = course_for_lesson(&lesson).await?;
    user.authorize(CoursePolicy::view, &course).await?;

    let progress =
        LessonProgress::first_where(LessonProgress::user_id.eq(user.id) & LessonProgress::lesson_id.eq(lesson.id))
            .await?;
    let percent = course_percent(user.id, course.id).await?;

    Ok(Json(ProgressResponse {
        lesson_id: lesson.id,
        position_seconds: progress.as_ref().map_or(0, |progress| progress.position_seconds),
        completed: progress.as_ref().is_some_and(|progress| progress.completed),
        course_percent: percent,
    }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProgress {
    #[serde(default)]
    #[validate(min_value(0))]
    pub position_seconds: Option<i64>,
    #[serde(default)]
    pub completed: bool,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    Valid(form): Valid<UpdateProgress>,
) -> laravel::Result<Json<ProgressResponse>> {
    let course = course_for_lesson(&lesson).await?;
    user.authorize(CoursePolicy::view, &course).await?;

    let existing =
        LessonProgress::first_where(LessonProgress::user_id.eq(user.id) & LessonProgress::lesson_id.eq(lesson.id))
            .await?;

    let position = form
        .position_seconds
        .unwrap_or_else(|| existing.as_ref().map_or(0, |progress| progress.position_seconds));
    let was_completed = existing.as_ref().is_some_and(|progress| progress.completed);
    let reached_threshold =
        lesson.duration_seconds > 0 && position.saturating_mul(100) >= lesson.duration_seconds.saturating_mul(90);
    let completed = form.completed || was_completed || reached_threshold;
    let completed_at = if completed {
        existing
            .as_ref()
            .and_then(|progress| progress.completed_at)
            .or_else(|| Some(laravel::now().timestamp()))
    } else {
        None
    };

    let progress = if let Some(mut progress) = existing {
        update!(progress {
            position_seconds: position,
            completed: completed,
            completed_at: completed_at,
        })
        .await?;
        progress
    } else {
        create!(LessonProgress {
            user: &user,
            lesson: &lesson,
            position_seconds: position,
            completed: completed,
            completed_at: completed_at,
        })
        .await?
    };

    let percent = course_percent(user.id, course.id).await?;

    Ok(Json(ProgressResponse {
        lesson_id: lesson.id,
        position_seconds: progress.position_seconds,
        completed: progress.completed,
        course_percent: percent,
    }))
}
