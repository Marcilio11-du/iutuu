use std::time::Duration;

use laravel::auth::Authenticated;
use laravel::http::Response;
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

#[laravel::query]
pub struct PlaylistQuery {
    pub variant: Option<String>,
}

async fn authorize_lesson(user: &User, lesson: &Lesson) -> laravel::Result<()> {
    let module = Module::find_or_fail(lesson.module_id).await?;
    let course = Course::find_or_fail(module.course_id).await?;
    user.authorize(CoursePolicy::view, &course).await?;
    user.authorize(LessonPolicy::view, lesson).await
}

fn playlist_key(lesson: &Lesson) -> laravel::Result<&str> {
    match lesson.playlist_key.as_deref().filter(|key| !key.trim().is_empty()) {
        Some(key) => Ok(key),
        None => laravel::abort!(409, "O vídeo desta aula ainda não está disponível."),
    }
}

fn segment_ttl(lesson: &Lesson) -> Duration {
    let duration = u64::try_from(lesson.duration_seconds).unwrap_or(0);
    Duration::from_secs(duration.saturating_add(PLAYBACK_URL_TTL_SECONDS))
}

fn parent_key(key: &str) -> &str {
    key.rsplit_once('/').map_or("", |(parent, _)| parent)
}

fn resolve_from_dir(dir: &str, relative: &str, allowed_base: &str) -> Option<String> {
    let relative = relative.trim();
    if relative.is_empty()
        || relative.starts_with('/')
        || relative.contains("://")
        || relative.contains('\\')
        || relative.contains('?')
        || relative.contains('#')
    {
        return None;
    }

    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }

    let resolved = parts.join("/");
    let allowed = if allowed_base.is_empty() {
        !resolved.is_empty()
    } else {
        resolved == allowed_base
            || resolved
                .strip_prefix(allowed_base)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    allowed.then_some(resolved)
}

fn encode_query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~' | b'/') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn relative_to_base<'a>(base_dir: &str, key: &'a str) -> Option<&'a str> {
    if base_dir.is_empty() {
        return Some(key);
    }
    key.strip_prefix(base_dir)?.strip_prefix('/')
}

fn variant_url(lesson: &Lesson, relative_key: &str) -> String {
    format!(
        "/lessons/{}/playback/playlist?variant={}",
        lesson.id,
        encode_query_value(relative_key)
    )
}

fn extract_uri_attributes(line: &str) -> Vec<&str> {
    let mut values = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("URI=\"") {
        let value_rest = &rest[start + 5..];
        let Some(end) = value_rest.find('"') else {
            break;
        };
        values.push(&value_rest[..end]);
        rest = &value_rest[end + 1..];
    }
    values
}

fn master_tag_line(lesson: &Lesson, base_dir: &str, line: &str) -> laravel::Result<String> {
    let mut rewritten = line.to_owned();
    for uri in extract_uri_attributes(line) {
        let key = resolve_from_dir(base_dir, uri, base_dir).ok_or_else(|| laravel::abort(502))?;
        if !key.ends_with(".m3u8") {
            return Err(laravel::abort(502));
        }
        let relative = relative_to_base(base_dir, &key).ok_or_else(|| laravel::abort(502))?;
        rewritten = rewritten.replace(
            &format!("URI=\"{uri}\""),
            &format!("URI=\"{}\"", variant_url(lesson, relative)),
        );
    }
    Ok(rewritten)
}

async fn read_playlist(key: &str) -> laravel::Result<String> {
    let bytes = laravel::storage::disk("r2")?
        .get(key)
        .await
        .map_err(|_| laravel::abort(404))?;
    String::from_utf8(bytes.to_vec()).map_err(|_| laravel::abort(502))
}

async fn master_playlist(lesson: &Lesson, key: &str) -> laravel::Result<String> {
    let base_dir = parent_key(key);
    let raw = read_playlist(key).await?;
    let mut output = String::with_capacity(raw.len());

    for line in raw.lines() {
        let trimmed = line.trim();
        let rewritten = if trimmed.is_empty() || trimmed.starts_with('#') {
            master_tag_line(lesson, base_dir, line)?
        } else {
            let resolved = resolve_from_dir(base_dir, trimmed, base_dir).ok_or_else(|| laravel::abort(502))?;
            if !resolved.ends_with(".m3u8") {
                return Err(laravel::abort(502));
            }
            let relative = relative_to_base(base_dir, &resolved).ok_or_else(|| laravel::abort(502))?;
            variant_url(lesson, relative)
        };
        output.push_str(&rewritten);
        output.push('\n');
    }

    Ok(output)
}

async fn media_playlist(lesson: &Lesson, master_key: &str, variant: &str) -> laravel::Result<String> {
    let base_dir = parent_key(master_key);
    let variant_key = resolve_from_dir(base_dir, variant, base_dir).ok_or_else(|| laravel::abort(404))?;
    if !variant_key.ends_with(".m3u8") {
        return Err(laravel::abort(404));
    }
    let variant_dir = parent_key(&variant_key);
    let raw = read_playlist(&variant_key).await?;
    let ttl = segment_ttl(lesson);
    let mut output = String::with_capacity(raw.len());

    for line in raw.lines() {
        let trimmed = line.trim();
        let mut rewritten = if trimmed.is_empty() || trimmed.starts_with('#') {
            line.to_owned()
        } else {
            let resolved = resolve_from_dir(variant_dir, trimmed, base_dir).ok_or_else(|| laravel::abort(502))?;
            r2::read_url(&resolved, ttl).await?
        };

        if line.contains("URI=\"") {
            for uri in extract_uri_attributes(line) {
                let resolved = resolve_from_dir(variant_dir, uri, base_dir).ok_or_else(|| laravel::abort(502))?;
                let signed = r2::read_url(&resolved, ttl).await?;
                rewritten = rewritten.replace(&format!("URI=\"{uri}\""), &format!("URI=\"{signed}\""));
            }
        }

        output.push_str(&rewritten);
        output.push('\n');
    }

    Ok(output)
}

pub async fn show(Authenticated(user): Authenticated<User>, lesson: Lesson) -> laravel::Result<Json<PlaybackResponse>> {
    authorize_lesson(&user, &lesson).await?;
    playlist_key(&lesson)?;
    let ttl = segment_ttl(&lesson);
    let expires_at = laravel::now().timestamp().checked_add(ttl).unwrap_or(Timestamp::MAX);

    Ok(Json(PlaybackResponse {
        playlist_url: format!("/lessons/{}/playback/playlist", lesson.id),
        expires_at,
    }))
}

pub async fn playlist(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    Query(query): Query<PlaylistQuery>,
) -> laravel::Result<Response> {
    authorize_lesson(&user, &lesson).await?;
    let master_key = playlist_key(&lesson)?;
    let body = match query.variant.as_deref() {
        Some(variant) => media_playlist(&lesson, master_key, variant).await?,
        None => master_playlist(&lesson, master_key).await?,
    };

    Ok(body
        .with_header("content-type", "application/vnd.apple.mpegurl")
        .with_header("cache-control", "private, no-store"))
}
