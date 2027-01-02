use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use serde::Serialize;

use crate::actions::markdown::{ensure_public_link, render_markdown};
use crate::models::{
    Challenge, ChallengeAttachment, ChallengeCompletion, ChallengePolicy, Course, CoursePolicy, Module, Role, User,
};

#[laravel::query]
pub struct ChallengeFilters {
    #[default]
    #[validate(max_length(20))]
    pub state: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChallengeRow {
    id: u64,
    title: String,
    course_title: String,
    done: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AttachmentView {
    label: String,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChallengeDetail {
    id: u64,
    title: String,
    body_html: String,
    attachments: Vec<AttachmentView>,
    done: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionResponse {
    challenge_id: u64,
    done: bool,
}

#[laravel::input]
pub struct ChallengeAttachmentInput {
    #[validate(required, max_length(100))]
    pub label: String,
    #[validate(required, max_length(500))]
    pub url: String,
}

#[laravel::input]
#[validate(authorize(ChallengePolicy::create))]
pub struct NewChallenge {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(20_000))]
    pub body: String,
    #[serde(default)]
    pub course_id: Option<u64>,
    #[serde(default)]
    pub module_id: Option<u64>,
    #[serde(default)]
    #[validate(max_items(20))]
    pub attachments: Vec<ChallengeAttachmentInput>,
}

#[laravel::input]
#[validate(authorize(ChallengePolicy::update, route("challenge")))]
pub struct UpdateChallenge {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(20_000))]
    pub body: String,
    #[serde(default)]
    pub course_id: Option<u64>,
    #[serde(default)]
    pub module_id: Option<u64>,
    #[serde(default)]
    #[validate(max_items(20))]
    pub attachments: Vec<ChallengeAttachmentInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SetCompletion {
    #[serde(default)]
    pub done: bool,
}

struct PreparedAttachment {
    label: String,
    url: String,
}

fn prepare_attachments(attachments: &[ChallengeAttachmentInput]) -> laravel::Result<Vec<PreparedAttachment>> {
    let mut prepared = Vec::with_capacity(attachments.len());
    for attachment in attachments {
        let label = attachment.label.trim();
        if label.is_empty() {
            invalid!(attachments => "A etiqueta do anexo é obrigatória.");
        }
        let raw_url = attachment.url.trim();
        let url = if raw_url.starts_with('/') {
            if raw_url.starts_with("//")
                || raw_url.contains('\\')
                || raw_url
                    .chars()
                    .any(|character| character.is_control() || character.is_whitespace())
            {
                invalid!(attachments => "O endereço do anexo tem de ser um caminho relativo ou um endereço público HTTP(S).");
            }
            raw_url.to_owned()
        } else {
            ensure_public_link(raw_url)?.0
        };
        prepared.push(PreparedAttachment {
            label: label.to_owned(),
            url,
        });
    }
    Ok(prepared)
}

async fn resolve_target(course_id: Option<u64>, module_id: Option<u64>) -> laravel::Result<(Course, Option<u64>)> {
    let module = match module_id {
        Some(module_id) => Some(match Module::find(module_id).await? {
            Some(module) => module,
            None => invalid!(module_id => "O módulo indicado não existe."),
        }),
        None => None,
    };

    let course_id = match (course_id, &module) {
        (Some(course_id), Some(module)) if module.course_id != course_id => {
            invalid!(module_id => "O módulo indicado não pertence ao curso escolhido.");
        }
        (Some(course_id), _) => course_id,
        (None, Some(module)) => module.course_id,
        (None, None) => invalid!(course_id => "Escolhe um curso ou um módulo."),
    };

    let course = match Course::find(course_id).await? {
        Some(course) => course,
        None => invalid!(course_id => "O curso indicado não existe."),
    };

    Ok((course, module.map(|module| module.id)))
}

async fn authorize_challenge(user: &User, challenge: &Challenge) -> laravel::Result<Course> {
    user.authorize(ChallengePolicy::view, challenge).await?;
    let course = Course::find_or_fail(challenge.course_id).await?;
    user.authorize(CoursePolicy::view, &course).await?;
    Ok(course)
}

async fn save_attachments(challenge: &Challenge, attachments: &[PreparedAttachment]) -> laravel::Result<()> {
    for (position, attachment) in attachments.iter().enumerate() {
        create!(ChallengeAttachment {
            challenge: challenge,
            label: attachment.label.as_str(),
            url: attachment.url.as_str(),
            position: position as i32,
        })
        .await?;
    }
    Ok(())
}

async fn replace_attachments(challenge: &Challenge, attachments: &[PreparedAttachment]) -> laravel::Result<()> {
    let existing = ChallengeAttachment::query()
        .filter(ChallengeAttachment::challenge_id.eq(challenge.id))
        .get()
        .await?;
    for attachment in existing {
        attachment.delete().await?;
    }
    save_attachments(challenge, attachments).await
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<ChallengeFilters>,
) -> laravel::Result<Page> {
    user.authorize(ChallengePolicy::view_any, ()).await?;

    let challenges = Challenge::query()
        .order_by(Challenge::title.asc())
        .order_by(Challenge::id.asc())
        .get()
        .await?;
    let course_ids: Vec<u64> = challenges.iter().map(|challenge| challenge.course_id).collect();
    let courses = if course_ids.is_empty() {
        Vec::new()
    } else {
        Course::query().filter(Course::id.is_in(course_ids)).get().await?
    };
    let courses_by_id: HashMap<u64, &Course> = courses.iter().map(|course| (course.id, course)).collect();

    let completions: HashSet<u64> = ChallengeCompletion::query()
        .filter(ChallengeCompletion::user_id.eq(user.id))
        .pluck(ChallengeCompletion::challenge_id)
        .await?
        .into_iter()
        .collect();

    let state = match filters.state.as_str() {
        "done" => "done",
        "todo" => "todo",
        _ => "all",
    };

    let rows: Vec<ChallengeRow> = challenges
        .into_iter()
        .filter_map(|challenge| {
            let course = courses_by_id.get(&challenge.course_id)?;
            if user.role != Role::Admin && !course.published {
                return None;
            }
            let done = completions.contains(&challenge.id);
            if (state == "done" && !done) || (state == "todo" && done) {
                return None;
            }
            Some(ChallengeRow {
                id: challenge.id,
                title: challenge.title,
                course_title: course.title.clone(),
                done,
            })
        })
        .collect();

    Ok(inertia::render(
        "challenges/Index",
        props! {
            challenges => rows,
            filters => serde_json::json!({ "state": state }),
        },
    ))
}

pub async fn show(Authenticated(user): Authenticated<User>, challenge: Challenge) -> laravel::Result<Page> {
    authorize_challenge(&user, &challenge).await?;

    let attachments = ChallengeAttachment::query()
        .filter(ChallengeAttachment::challenge_id.eq(challenge.id))
        .order_by(ChallengeAttachment::position.asc())
        .order_by(ChallengeAttachment::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|attachment| AttachmentView {
            label: attachment.label,
            url: attachment.url,
        })
        .collect();
    let done = ChallengeCompletion::first_where(
        ChallengeCompletion::user_id.eq(user.id) & ChallengeCompletion::challenge_id.eq(challenge.id),
    )
    .await?
    .is_some();

    let detail = ChallengeDetail {
        id: challenge.id,
        title: challenge.title,
        body_html: render_markdown(&challenge.body),
        attachments,
        done,
    };

    Ok(inertia::render("challenges/Show", props! { challenge => detail }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ChallengePolicy::create, ()).await?;

    Ok(inertia::render("challenges/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewChallenge>,
) -> laravel::Result<Redirect> {
    user.authorize(ChallengePolicy::create, ()).await?;

    let (course, module_id) = resolve_target(form.course_id, form.module_id).await?;
    let attachments = prepare_attachments(&form.attachments)?;
    let title = form.title.trim();
    if title.is_empty() {
        invalid!(title => "O título é obrigatório.");
    }
    let body = form.body.trim();

    db::transaction(async |_| {
        let challenge = create!(Challenge {
            course: &course,
            module_id: module_id,
            title: title,
            body: body,
        })
        .await?;
        save_attachments(&challenge, &attachments).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/challenges"))
}

pub async fn edit(Authenticated(user): Authenticated<User>, challenge: Challenge) -> laravel::Result<Page> {
    user.authorize(ChallengePolicy::update, &challenge).await?;

    Ok(inertia::render("challenges/Edit", props! { challenge }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut challenge: Challenge,
    Valid(form): Valid<UpdateChallenge>,
) -> laravel::Result<Redirect> {
    user.authorize(ChallengePolicy::update, &challenge).await?;

    let (course, module_id) = resolve_target(form.course_id, form.module_id).await?;
    let attachments = prepare_attachments(&form.attachments)?;
    let title = form.title.trim();
    if title.is_empty() {
        invalid!(title => "O título é obrigatório.");
    }
    let body = form.body.trim();

    db::transaction(async |_| {
        update!(challenge {
            course: &course,
            course_id: course.id,
            module_id: module_id,
            title: title,
            body: body,
        })
        .await?;
        replace_attachments(&challenge, &attachments).await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to("/challenges"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, challenge: Challenge) -> laravel::Result<Redirect> {
    user.authorize(ChallengePolicy::delete, &challenge).await?;

    challenge.delete().await?;

    Ok(Redirect::to("/challenges"))
}

async fn set_done(user: &User, challenge: &Challenge, done: bool) -> laravel::Result<Json<CompletionResponse>> {
    authorize_challenge(user, challenge).await?;

    let user_id = user.id;
    let challenge_id = challenge.id;
    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id as i64))
            .select(["id"])
            .lock_for_update()
            .first::<(i64,)>()
            .await?;

        let existing = ChallengeCompletion::first_where(
            ChallengeCompletion::user_id.eq(user_id) & ChallengeCompletion::challenge_id.eq(challenge_id),
        )
        .await?;
        if done {
            if existing.is_none() {
                create!(ChallengeCompletion {
                    user: user,
                    challenge: challenge,
                    completed_at: laravel::now().timestamp(),
                })
                .await?;
            }
        } else if let Some(completion) = existing {
            completion.delete().await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(CompletionResponse {
        challenge_id: challenge.id,
        done,
    }))
}

pub async fn complete(
    Authenticated(user): Authenticated<User>,
    challenge: Challenge,
) -> laravel::Result<Json<CompletionResponse>> {
    set_done(&user, &challenge, true).await
}

pub async fn uncomplete(
    Authenticated(user): Authenticated<User>,
    challenge: Challenge,
) -> laravel::Result<Json<CompletionResponse>> {
    set_done(&user, &challenge, false).await
}

pub async fn set_completion(
    Authenticated(user): Authenticated<User>,
    challenge: Challenge,
    Valid(form): Valid<SetCompletion>,
) -> laravel::Result<Json<CompletionResponse>> {
    set_done(&user, &challenge, form.done).await
}
