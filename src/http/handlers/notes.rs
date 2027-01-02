use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::http::{Created, NoContent};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Valid, invalid};
use serde::Serialize;

use crate::models::{Course, CoursePolicy, Lesson, LessonPolicy, Module, Note, NotePolicy, User};

#[laravel::query]
pub struct NoteFilters {
    #[default]
    #[validate(max_length(100))]
    pub q: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonNoteResponse {
    id: u64,
    second: i64,
    text: String,
    created_at: Timestamp,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NoteListItem {
    id: u64,
    second: i64,
    text: String,
    lesson_id: u64,
    lesson_title: String,
    course_title: String,
    created_at: Timestamp,
}

impl From<&Note> for LessonNoteResponse {
    fn from(note: &Note) -> Self {
        Self {
            id: note.id,
            second: note.second,
            text: note.text.clone(),
            created_at: note.created_at,
        }
    }
}

async fn authorize_lesson(user: &User, lesson: &Lesson) -> laravel::Result<()> {
    let module = Module::find_or_fail(lesson.module_id).await?;
    let course = Course::find_or_fail(module.course_id).await?;
    user.authorize(CoursePolicy::view, &course).await?;
    user.authorize(LessonPolicy::view, lesson).await?;
    Ok(())
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<NoteFilters>,
) -> laravel::Result<Page> {
    let search = filters.q.trim();
    let mut query = Note::query()
        .filter(Note::user_id.eq(user.id))
        .order_by(Note::created_at.desc())
        .order_by(Note::id.desc());
    if !search.is_empty() {
        query = query.filter(Note::text.contains(search));
    }

    let notes = query
        .paginate(15)
        .page(u64::from(filters.page))
        .await?
        .with_query_string();

    let lesson_ids: Vec<u64> = notes.items().iter().map(|note| note.lesson_id).collect();
    let lessons = if lesson_ids.is_empty() {
        Vec::new()
    } else {
        Lesson::query().filter(Lesson::id.is_in(lesson_ids)).get().await?
    };
    let lessons_by_id: HashMap<u64, &Lesson> = lessons.iter().map(|lesson| (lesson.id, lesson)).collect();

    let module_ids: Vec<u64> = lessons.iter().map(|lesson| lesson.module_id).collect();
    let modules = if module_ids.is_empty() {
        Vec::new()
    } else {
        Module::query().filter(Module::id.is_in(module_ids)).get().await?
    };
    let modules_by_id: HashMap<u64, &Module> = modules.iter().map(|module| (module.id, module)).collect();

    let course_ids: Vec<u64> = modules.iter().map(|module| module.course_id).collect();
    let courses = if course_ids.is_empty() {
        Vec::new()
    } else {
        Course::query().filter(Course::id.is_in(course_ids)).get().await?
    };
    let courses_by_id: HashMap<u64, &Course> = courses.iter().map(|course| (course.id, course)).collect();

    let notes = notes.map(|note| {
        let lesson = lessons_by_id.get(&note.lesson_id);
        let course = lesson
            .and_then(|lesson| modules_by_id.get(&lesson.module_id))
            .and_then(|module| courses_by_id.get(&module.course_id));
        NoteListItem {
            id: note.id,
            second: note.second,
            text: note.text,
            lesson_id: note.lesson_id,
            lesson_title: lesson.map_or_else(String::new, |lesson| lesson.title.clone()),
            course_title: course.map_or_else(String::new, |course| course.title.clone()),
            created_at: note.created_at,
        }
    });

    Ok(inertia::render(
        "notes/Index",
        props! {
            notes => notes,
            filters => serde_json::json!({ "q": filters.q }),
        },
    ))
}

pub async fn lesson_index(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
) -> laravel::Result<Json<Vec<LessonNoteResponse>>> {
    authorize_lesson(&user, &lesson).await?;

    let notes = Note::query()
        .filter(Note::user_id.eq(user.id) & Note::lesson_id.eq(lesson.id))
        .order_by(Note::second.asc())
        .order_by(Note::id.asc())
        .get()
        .await?;

    Ok(Json(notes.iter().map(LessonNoteResponse::from).collect()))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreNote {
    #[validate(required, min_value(0))]
    pub second: i64,
    #[validate(required, max_length(2000))]
    pub text: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    lesson: Lesson,
    Valid(form): Valid<StoreNote>,
) -> laravel::Result<Created<LessonNoteResponse>> {
    authorize_lesson(&user, &lesson).await?;

    let text = form.text.trim();
    if text.is_empty() {
        invalid!(text => "A nota não pode estar vazia.");
    }

    let note = create!(Note {
        user: &user,
        lesson: &lesson,
        second: form.second,
        text: text,
    })
    .await?;

    Ok(Created(LessonNoteResponse::from(&note)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateNote {
    #[serde(default)]
    #[validate(min_value(0))]
    pub second: Option<i64>,
    #[serde(default)]
    #[validate(min_length(1), max_length(2000))]
    pub text: Option<String>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut note: Note,
    Valid(form): Valid<UpdateNote>,
) -> laravel::Result<Json<LessonNoteResponse>> {
    user.authorize(NotePolicy::update, &note).await?;

    let text = match form.text {
        Some(text) => {
            let text = text.trim();
            if text.is_empty() {
                invalid!(text => "A nota não pode estar vazia.");
            }
            text.to_owned()
        }
        None => note.text.clone(),
    };
    let second = form.second.unwrap_or(note.second);

    update!(note {
        second: second,
        text: text,
    })
    .await?;

    Ok(Json(LessonNoteResponse::from(&note)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, note: Note) -> laravel::Result<NoContent> {
    user.authorize(NotePolicy::delete, &note).await?;

    note.delete().await?;

    Ok(NoContent)
}
