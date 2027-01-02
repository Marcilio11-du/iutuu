use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Valid, invalid};
use serde::Serialize;

use crate::actions::markdown::{ensure_public_link, public_link_url, render_markdown};
use crate::models::{Project, ProjectLink, ProjectPolicy, User};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectLinkSummary {
    label: String,
    icon: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectSummary {
    id: u64,
    title: String,
    cover_url: Option<String>,
    links: Vec<ProjectLinkSummary>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectLinkView {
    label: String,
    url: String,
    icon: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectDetail {
    id: u64,
    title: String,
    cover_url: Option<String>,
    description_html: String,
    links: Vec<ProjectLinkView>,
}

fn ensure_cover(raw: Option<&str>) -> laravel::Result<Option<String>> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let raw = raw.trim();
    if raw.is_empty() {
        return Ok(None);
    }
    if raw.starts_with('/') {
        if raw.starts_with("//")
            || raw.contains('\\')
            || raw
                .chars()
                .any(|character| character.is_control() || character.is_whitespace())
        {
            invalid!(cover_url => "A capa tem de ser um caminho relativo ou um endereço público HTTP(S).");
        }
        return Ok(Some(raw.to_owned()));
    }
    match public_link_url(raw) {
        Some((url, _)) => Ok(Some(url)),
        None => invalid!(cover_url => "A capa tem de ser um caminho relativo ou um endereço público HTTP(S)."),
    }
}

#[laravel::input]
pub struct ProjectLinkInput {
    #[validate(required, max_length(100))]
    pub label: String,
    #[validate(required, max_length(500))]
    pub url: String,
}

#[laravel::input]
#[validate(authorize(ProjectPolicy::create))]
pub struct NewProject {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(500))]
    pub cover_url: Option<String>,
    #[serde(default)]
    #[validate(max_length(20_000))]
    pub description: String,
    #[serde(default)]
    #[validate(max_items(20))]
    pub links: Vec<ProjectLinkInput>,
}

#[laravel::input]
#[validate(authorize(ProjectPolicy::update, route("project")))]
pub struct UpdateProject {
    #[validate(required, max_length(255))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(500))]
    pub cover_url: Option<String>,
    #[serde(default)]
    #[validate(max_length(20_000))]
    pub description: String,
    #[serde(default)]
    #[validate(max_items(20))]
    pub links: Vec<ProjectLinkInput>,
}

struct PreparedLink {
    label: String,
    url: String,
    icon: String,
}

fn prepare_links(links: &[ProjectLinkInput]) -> laravel::Result<Vec<PreparedLink>> {
    let mut prepared = Vec::with_capacity(links.len());
    for link in links {
        let label = link.label.trim();
        if label.is_empty() {
            invalid!(links => "A etiqueta da ligação é obrigatória.");
        }
        let (url, icon) = ensure_public_link(&link.url)?;
        prepared.push(PreparedLink {
            label: label.to_owned(),
            url,
            icon,
        });
    }
    Ok(prepared)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view_any, ()).await?;

    let projects = Project::query()
        .order_by(Project::title.asc())
        .order_by(Project::id.asc())
        .get()
        .await?;
    let project_ids: Vec<u64> = projects.iter().map(|project| project.id).collect();
    let links = if project_ids.is_empty() {
        Vec::new()
    } else {
        ProjectLink::query()
            .filter(ProjectLink::project_id.is_in(project_ids))
            .order_by(ProjectLink::position.asc())
            .order_by(ProjectLink::id.asc())
            .get()
            .await?
    };
    let mut links_by_project: HashMap<u64, Vec<ProjectLinkSummary>> = HashMap::new();
    for link in links {
        links_by_project
            .entry(link.project_id)
            .or_default()
            .push(ProjectLinkSummary {
                label: link.label,
                icon: link.icon,
            });
    }

    let projects: Vec<ProjectSummary> = projects
        .into_iter()
        .map(|project| ProjectSummary {
            id: project.id,
            title: project.title,
            cover_url: project.cover_url,
            links: links_by_project.remove(&project.id).unwrap_or_default(),
        })
        .collect();

    Ok(inertia::render("projects/Index", props! { projects }))
}

pub async fn show(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::view, &project).await?;

    let links = ProjectLink::query()
        .filter(ProjectLink::project_id.eq(project.id))
        .order_by(ProjectLink::position.asc())
        .order_by(ProjectLink::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|link| ProjectLinkView {
            label: link.label,
            url: link.url,
            icon: link.icon,
        })
        .collect();

    let detail = ProjectDetail {
        id: project.id,
        title: project.title,
        cover_url: project.cover_url,
        description_html: render_markdown(&project.description),
        links,
    };

    Ok(inertia::render("projects/Show", props! { project => detail }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::create, ()).await?;

    Ok(inertia::render("projects/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewProject>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::create, ()).await?;

    let cover_url = ensure_cover(form.cover_url.as_deref())?;
    let links = prepare_links(&form.links)?;
    let title = form.title.trim();
    if title.is_empty() {
        invalid!(title => "O título é obrigatório.");
    }
    let description = form.description.trim();

    db::transaction(async |_| {
        let project = create!(Project {
            title: title,
            cover_url: cover_url,
            description: description,
        })
        .await?;

        for (position, link) in links.iter().enumerate() {
            create!(ProjectLink {
                project: &project,
                label: link.label.as_str(),
                url: link.url.as_str(),
                icon: link.icon.as_str(),
                position: position as i32,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/projects"))
}

pub async fn edit(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(ProjectPolicy::update, &project).await?;

    Ok(inertia::render("projects/Edit", props! { project }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(form): Valid<UpdateProject>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::update, &project).await?;

    let cover_url = ensure_cover(form.cover_url.as_deref())?;
    let links = prepare_links(&form.links)?;
    let title = form.title.trim();
    if title.is_empty() {
        invalid!(title => "O título é obrigatório.");
    }
    let description = form.description.trim();

    db::transaction(async |_| {
        update!(project {
            title: title,
            cover_url: cover_url,
            description: description,
        })
        .await?;

        let existing = ProjectLink::query()
            .filter(ProjectLink::project_id.eq(project.id))
            .get()
            .await?;
        for link in existing {
            link.delete().await?;
        }

        for (position, link) in links.iter().enumerate() {
            create!(ProjectLink {
                project: &project,
                label: link.label.as_str(),
                url: link.url.as_str(),
                icon: link.icon.as_str(),
                position: position as i32,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/projects"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::delete, &project).await?;

    project.delete().await?;

    Ok(Redirect::to("/projects"))
}
