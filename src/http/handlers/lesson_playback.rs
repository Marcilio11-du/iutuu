use std::time::Duration;

use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Course, CoursePolicy, Lesson, LessonPolicy, Module, User};
use crate::services::r2;

const PLAYBACK_URL_TTL_SECONDS: u64 = 300;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackResponse {
    playlist_url: String,
    expires_at: Timestamp,
}

pub async fn show(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Json<PlaybackResponse>> {
    let module = Module::find_or_fail(lesson.module_id).await?;
    let course = Course::find_or_fail(module.course_id).await?;
    user.authorize(CoursePolicy::view, &course).await?;
    user.authorize(LessonPolicy::view, &lesson).await?;

    let Some(playlist_key) = lesson.playlist_key.as_deref().filter(|key| !key.trim().is_empty()) else {
        laravel::abort!(409, "O vídeo desta aula ainda não está disponível.");
    };

    let ttl = Duration::from_secs(PLAYBACK_URL_TTL_SECONDS);
    let playlist_url = r2::read_url(playlist_key, ttl).await?;
    let expires_at = laravel::now().timestamp().checked_add(ttl).unwrap_or(Timestamp::MAX);

    Ok(Json(PlaybackResponse {
        playlist_url,
        expires_at,
    }))
}
