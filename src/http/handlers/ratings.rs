use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::db::{self, col};
use laravel::http::NoContent;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Serialize;

use crate::models::{Course, CoursePolicy, Rating, User};

#[laravel::query]
pub struct RecommendationFilters {
    pub area: Option<String>,
    pub min_rating: Option<f64>,
    #[default]
    #[validate(max_length(100))]
    pub q: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingSummary {
    course_id: u64,
    average: Option<f64>,
    count: usize,
    my_score: Option<i32>,
    my_comment: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecommendedCourse {
    id: u64,
    title: String,
    summary: String,
    area: String,
    average_rating: Option<f64>,
    ratings_count: usize,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RateCourse {
    #[validate(required, min_value(1), max_value(5))]
    pub score: i32,
    #[serde(default)]
    #[validate(max_length(2000))]
    pub comment: Option<String>,
}

async fn course_scores(course_id: u64) -> laravel::Result<(Option<f64>, usize)> {
    let scores: Vec<i32> = Rating::query()
        .filter(Rating::course_id.eq(course_id))
        .pluck(Rating::score)
        .await?;
    let count = scores.len();
    let average = if count == 0 {
        None
    } else {
        Some(scores.iter().map(|score| f64::from(*score)).sum::<f64>() / count as f64)
    };
    Ok((average, count))
}

async fn summary_for(user_id: u64, course_id: u64) -> laravel::Result<RatingSummary> {
    let (average, count) = course_scores(course_id).await?;
    let mine = Rating::first_where(Rating::user_id.eq(user_id) & Rating::course_id.eq(course_id)).await?;
    Ok(RatingSummary {
        course_id,
        average,
        count,
        my_score: mine.as_ref().map(|rating| rating.score),
        my_comment: mine.map(|rating| rating.comment),
    })
}

pub async fn show(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<Json<RatingSummary>> {
    user.authorize(CoursePolicy::view, &course).await?;
    Ok(Json(summary_for(user.id, course.id).await?))
}

pub async fn rate(
    Authenticated(user): Authenticated<User>,
    course: Course,
    Valid(form): Valid<RateCourse>,
) -> laravel::Result<Json<RatingSummary>> {
    user.authorize(CoursePolicy::view, &course).await?;

    let comment = form.comment.as_deref().unwrap_or("").trim().to_owned();
    let score = form.score;
    let user_id = user.id;
    let course_id = course.id;

    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id as i64))
            .select(["id"])
            .lock_for_update()
            .first::<(i64,)>()
            .await?;

        let existing = Rating::first_where(Rating::user_id.eq(user_id) & Rating::course_id.eq(course_id)).await?;
        if let Some(mut rating) = existing {
            update!(rating {
                score: score,
                comment: comment.clone(),
            })
            .await?;
        } else {
            create!(Rating {
                user: &user,
                course: &course,
                score: score,
                comment: comment.clone(),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(summary_for(user_id, course_id).await?))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, course: Course) -> laravel::Result<NoContent> {
    user.authorize(CoursePolicy::view, &course).await?;

    if let Some(rating) = Rating::first_where(Rating::user_id.eq(user.id) & Rating::course_id.eq(course.id)).await? {
        rating.delete().await?;
    }

    Ok(NoContent)
}

pub async fn recommendations(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<RecommendationFilters>,
) -> laravel::Result<Page> {
    let search = filters.q.trim();
    let mut query = Course::query()
        .filter(Course::published.eq(true))
        .order_by(Course::title.asc())
        .order_by(Course::id.asc());
    if !search.is_empty() {
        query = query.filter(Course::title.contains(search));
    }
    let courses = query.get().await?;

    let course_ids: Vec<u64> = courses.iter().map(|course| course.id).collect();
    let ratings = if course_ids.is_empty() {
        Vec::new()
    } else {
        Rating::query()
            .filter(Rating::course_id.is_in(course_ids.clone()))
            .get()
            .await?
    };
    let mut scores: HashMap<u64, (f64, usize)> = HashMap::new();
    for rating in ratings {
        let entry = scores.entry(rating.course_id).or_insert((0.0, 0));
        entry.0 += f64::from(rating.score);
        entry.1 += 1;
    }

    let rated_course_ids: Vec<u64> = Rating::query()
        .filter(Rating::user_id.eq(user.id))
        .pluck(Rating::course_id)
        .await?;
    let preferred_areas: HashSet<String> = if rated_course_ids.is_empty() {
        HashSet::new()
    } else {
        Course::query()
            .filter(Course::id.is_in(rated_course_ids))
            .get()
            .await?
            .into_iter()
            .map(|course| course.area.trim().to_ascii_lowercase())
            .filter(|area| !area.is_empty())
            .collect()
    };

    let area_filter = filters.area.as_deref().map(str::trim).filter(|area| !area.is_empty());
    let min_rating = filters.min_rating;

    let mut entries: Vec<(bool, RecommendedCourse)> = courses
        .into_iter()
        .filter_map(|course| {
            if let Some(area) = area_filter
                && !course.area.eq_ignore_ascii_case(area)
            {
                return None;
            }

            let statistics = scores.get(&course.id).copied();
            let average = statistics.map(|(sum, count)| sum / count as f64);
            let count = statistics.map_or(0, |(_, count)| count);
            if let Some(minimum) = min_rating
                && average.is_none_or(|average| average < minimum)
            {
                return None;
            }

            let same_area = preferred_areas.contains(&course.area.trim().to_ascii_lowercase());
            Some((
                same_area,
                RecommendedCourse {
                    id: course.id,
                    title: course.title,
                    summary: course.description,
                    area: course.area,
                    average_rating: average,
                    ratings_count: count,
                },
            ))
        })
        .collect();

    entries.sort_by(|(left_same, left), (right_same, right)| {
        right_same
            .cmp(left_same)
            .then_with(|| {
                right
                    .average_rating
                    .unwrap_or(-1.0)
                    .total_cmp(&left.average_rating.unwrap_or(-1.0))
            })
            .then_with(|| right.ratings_count.cmp(&left.ratings_count))
            .then_with(|| left.title.cmp(&right.title))
    });

    let recommendations: Vec<RecommendedCourse> = entries.into_iter().map(|(_, course)| course).collect();

    Ok(inertia::render(
        "recommendations/Index",
        props! {
            recommendations => recommendations,
            filters => serde_json::json!({
                "area": area_filter.unwrap_or(""),
                "minRating": min_rating,
                "q": search,
            }),
        },
    ))
}
