use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::Valid;
use serde::Serialize;

use crate::actions::accounts::{AccountOrigin, NewAccount, create_account, deactivate_account};
use crate::models::{Role, User};
use crate::policies::StudentPolicy;

#[laravel::query]
#[derive(Serialize)]
pub struct StudentFilters {
    #[default]
    #[validate(max_length(100))]
    pub q: String,
    #[default = 1]
    #[validate(min_value(1))]
    pub page: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StudentSummary {
    id: u64,
    name: String,
    email: String,
    active: bool,
    last_seen_at: Option<Timestamp>,
}

pub async fn index(
    Authenticated(admin): Authenticated<User>,
    Query(filters): Query<StudentFilters>,
) -> laravel::Result<Page> {
    admin.authorize(StudentPolicy::view_any, ()).await?;

    let mut query = User::query()
        .filter(User::role.eq(Role::Student))
        .order_by(User::name.asc())
        .order_by(User::id.asc());

    let search = filters.q.trim();
    if !search.is_empty() {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }

    let students = query
        .paginate(15)
        .page(u64::from(filters.page))
        .await?
        .with_query_string();

    let ids: Vec<i64> = students.items().iter().map(|user| user.id as i64).collect();
    let mut last_seen = HashMap::new();
    if !ids.is_empty() {
        let rows: Vec<(i64, Timestamp)> = db::table("sessions")
            .filter(col("user_id").is_in(ids))
            .order_by(col("last_activity").desc())
            .select(["user_id", "last_activity"])
            .get()
            .await?;
        for (user_id, activity) in rows {
            last_seen.entry(user_id).or_insert(activity);
        }
    }

    let students = students.map(|user| StudentSummary {
        last_seen_at: last_seen.get(&(user.id as i64)).cloned(),
        id: user.id,
        name: user.name,
        email: user.email,
        active: user.active,
    });

    Ok(inertia::render(
        "students/Index",
        props! {
            students => students,
            filters => serde_json::json!({ "q": filters.q }),
        },
    ))
}

pub async fn create(Authenticated(admin): Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(StudentPolicy::create, ()).await?;

    Ok(inertia::render("students/Create", props! {}))
}

#[laravel::input]
#[validate(authorize(StudentPolicy::create))]
pub struct NewStudent {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

pub async fn store(Valid(form): Valid<NewStudent>) -> laravel::Result<Redirect> {
    create_account(
        AccountOrigin::Admin,
        NewAccount {
            name: form.name,
            email: form.email,
            password: form.password,
        },
    )
    .await?;

    Ok(Redirect::to("/students"))
}

pub async fn edit(Authenticated(admin): Authenticated<User>, student: User) -> laravel::Result<Page> {
    admin.authorize(StudentPolicy::update, &student).await?;

    Ok(inertia::render("students/Edit", props! { student }))
}

#[laravel::input]
#[validate(authorize(StudentPolicy::update, route("user")))]
pub struct UpdateStudent {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = route("user")))]
    pub email: String,
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut student: User,
    Valid(form): Valid<UpdateStudent>,
) -> laravel::Result<Redirect> {
    admin.authorize(StudentPolicy::update, &student).await?;

    update!(student {
        name: form.name.trim(),
        email: form.email.trim(),
    })
    .await?;

    Ok(Redirect::to("/students"))
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, student: User) -> laravel::Result<Redirect> {
    admin.authorize(StudentPolicy::delete, &student).await?;

    deactivate_account(student.id).await?;

    Ok(Redirect::to("/students"))
}
