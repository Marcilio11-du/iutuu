use app::models::{Course, Rating, User};
use laravel::model::create;
use laravel::testing::{TestResponse, prelude::*};

async fn rate(app: &Application, student: &User, course: &Course, score: i32) -> TestResponse {
    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(student)
        .json(json!({ "score": score }))
        .await
}

async fn published_course(title: &str, area: &str) -> laravel::Result<Course> {
    create!(Course {
        title: title,
        area: area,
        published: true,
    })
    .await
}

#[laravel::test]
async fn guests_cannot_rate_or_see_recommendations(app: Application) -> laravel::Result<()> {
    let course = published_course("Curso", "Rust").await?;

    app.get(format!("/courses/{}/ratings", course.id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/courses/{}/ratings", course.id))
        .json(json!({ "score": 5 }))
        .await
        .assert_unauthorized();
    app.get("/recommendations").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn students_rate_courses_and_see_the_average(app: Application) -> laravel::Result<()> {
    let ana = User::factory().student().create().await?;
    let bruno = User::factory().student().create().await?;
    let course = published_course("Curso de Rust", "Rust").await?;

    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(&ana)
        .json(json!({ "score": 5, "comment": "Muito bom" }))
        .await
        .assert_ok()
        .assert_json_path("courseId", course.id)
        .assert_json_path("average", 5.0)
        .assert_json_path("count", 1)
        .assert_json_path("myScore", 5)
        .assert_json_path("myComment", "Muito bom");

    app.put(format!("/courses/{}/rating", course.id))
        .acting_as(&bruno)
        .json(json!({ "score": 4, "comment": "" }))
        .await
        .assert_ok()
        .assert_json_path("average", 4.5)
        .assert_json_path("count", 2)
        .assert_json_path("myScore", 4);

    app.get(format!("/courses/{}/ratings", course.id))
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_json_path("average", 4.5)
        .assert_json_path("count", 2)
        .assert_json_path("myScore", 4);

    app.get(format!("/courses/{}", course.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Show")
        .equals("course.area", "Rust")
        .equals("course.averageRating", 4.5)
        .equals("course.ratingsCount", 2)
        .equals("course.myRating", 5);

    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(&ana)
        .json(json!({ "score": 3, "comment": "Mudei de opinião" }))
        .await
        .assert_ok()
        .assert_json_path("average", 3.5)
        .assert_json_path("count", 2)
        .assert_json_path("myScore", 3);
    assert_eq!(
        Rating::query().filter(Rating::course_id.eq(course.id)).count().await?,
        2
    );

    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(&ana)
        .json(json!({ "score": 6 }))
        .await
        .assert_unprocessable();
    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(&ana)
        .json(json!({ "score": 0 }))
        .await
        .assert_unprocessable();

    app.delete(format!("/courses/{}/rating", course.id))
        .acting_as(&ana)
        .await
        .assert_no_content();

    app.get(format!("/courses/{}/ratings", course.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_json_path("average", 4.0)
        .assert_json_path("count", 1)
        .assert_json_path("myScore", serde_json::Value::Null);

    app.get(format!("/courses/{}", course.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_inertia()
        .component("courses/Show")
        .equals("course.averageRating", 4.0)
        .equals("course.ratingsCount", 1)
        .equals("course.myRating", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn students_cannot_rate_unpublished_courses(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = create!(Course {
        title: "Rascunho",
        published: false,
    })
    .await?;

    app.get(format!("/courses/{}/ratings", course.id))
        .acting_as(&student)
        .await
        .assert_not_found();
    app.post(format!("/courses/{}/ratings", course.id))
        .acting_as(&student)
        .json(json!({ "score": 5 }))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn recommendations_rank_same_area_and_highest_rated_with_filters(app: Application) -> laravel::Result<()> {
    let alice = User::factory().student().create().await?;
    let bob = User::factory().student().create().await?;
    let carol = User::factory().student().create().await?;
    let admin = User::factory().admin().create().await?;

    let rust_advanced = published_course("Rust Avançado", "Rust").await?;
    let rust_basics = published_course("Rust Básico", "Rust").await?;
    let python_c = published_course("Python C", "Python").await?;
    let python_d = published_course("Python D", "Python").await?;
    let draft = create!(Course {
        title: "Rust Rascunho",
        area: "Rust",
        published: false,
    })
    .await?;

    app.post(format!("/courses/{}/ratings", rust_advanced.id))
        .acting_as(&bob)
        .json(json!({ "score": 5 }))
        .await
        .assert_ok();
    app.post(format!("/courses/{}/ratings", rust_basics.id))
        .acting_as(&alice)
        .json(json!({ "score": 3 }))
        .await
        .assert_ok();
    app.post(format!("/courses/{}/ratings", python_c.id))
        .acting_as(&bob)
        .json(json!({ "score": 4 }))
        .await
        .assert_ok();
    app.post(format!("/courses/{}/ratings", python_c.id))
        .acting_as(&carol)
        .json(json!({ "score": 5 }))
        .await
        .assert_ok();
    app.post(format!("/courses/{}/ratings", draft.id))
        .acting_as(&admin)
        .json(json!({ "score": 5 }))
        .await
        .assert_ok();

    app.get("/recommendations")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("recommendations/Index")
        .has_count("recommendations", 4)
        .equals("recommendations.0.id", rust_advanced.id)
        .equals("recommendations.0.averageRating", 5.0)
        .equals("recommendations.1.id", rust_basics.id)
        .equals("recommendations.2.id", python_c.id)
        .equals("recommendations.2.averageRating", 4.5)
        .equals("recommendations.3.id", python_d.id)
        .equals("filters.area", "")
        .equals("filters.q", "");

    app.get("/recommendations?area=Python")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("recommendations/Index")
        .has_count("recommendations", 2)
        .equals("recommendations.0.id", python_c.id)
        .equals("recommendations.1.id", python_d.id)
        .equals("filters.area", "Python");

    app.get("/recommendations?min_rating=4")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("recommendations/Index")
        .has_count("recommendations", 2)
        .equals("recommendations.0.id", rust_advanced.id)
        .equals("recommendations.1.id", python_c.id)
        .equals("filters.minRating", 4.0);

    app.get("/recommendations?q=Python")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("recommendations/Index")
        .has_count("recommendations", 2)
        .equals("recommendations.0.id", python_c.id)
        .equals("recommendations.1.id", python_d.id)
        .equals("filters.q", "Python");

    app.get("/courses/recommended?area=Python")
        .acting_as(&alice)
        .await
        .assert_ok()
        .assert_inertia()
        .component("recommendations/Index")
        .has_count("recommendations", 2);

    Ok(())
}

#[laravel::test]
async fn simultaneous_ratings_from_the_same_student_are_merged(app: Application) -> laravel::Result<()> {
    let student = User::factory().student().create().await?;
    let course = published_course("Curso de Rust", "Rust").await?;

    let (first, second) = tokio::join!(rate(&app, &student, &course, 5), rate(&app, &student, &course, 4));

    first.assert_ok();
    second.assert_ok();
    assert_eq!(
        Rating::query().filter(Rating::course_id.eq(course.id)).count().await?,
        1
    );

    app.get(format!("/courses/{}/ratings", course.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_json_path("count", 1);

    Ok(())
}
