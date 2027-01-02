use app::models::{Challenge, ChallengeAttachment, ChallengeCompletion, Course, Module, User};
use laravel::model::create;
use laravel::testing::{TestResponse, prelude::*};

async fn complete_challenge(app: &Application, student: &User, challenge_id: u64) -> TestResponse {
    app.post(format!("/challenges/{challenge_id}/complete"))
        .acting_as(student)
        .await
}

async fn course_with_module(title: &str, published: bool) -> laravel::Result<(Course, Module)> {
    let course = create!(Course {
        title: title,
        published: published,
    })
    .await?;
    let module = create!(Module {
        course: &course,
        title: "Módulo",
    })
    .await?;
    Ok((course, module))
}

#[laravel::test]
async fn guests_cannot_access_challenges(app: Application) -> laravel::Result<()> {
    app.get("/challenges").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn admin_creates_a_sanitised_challenge_with_a_course_and_attachments(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;
    let (course, _module) = course_with_module("Curso de Rust", true).await?;

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({
            "title": "Desafio de Rust",
            "body": "# Enunciado\n\nImplementa `main`.\n\n<script>alert(1)</script>",
            "course_id": course.id,
            "attachments": [{ "label": "Ficheiro", "url": "https://example.com/f.pdf" }]
        }))
        .await
        .assert_redirect_to("/challenges");

    let challenge = Challenge::first_where(Challenge::title.eq("Desafio de Rust"))
        .await?
        .expect("challenge was created");
    assert_eq!(challenge.course_id, course.id);
    assert_eq!(challenge.module_id, None);
    let attachments = ChallengeAttachment::query()
        .filter(ChallengeAttachment::challenge_id.eq(challenge.id))
        .get()
        .await?;
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].url, "https://example.com/f.pdf");

    app.get("/challenges")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Index")
        .has_count("challenges", 1)
        .equals("challenges.0.id", challenge.id)
        .equals("challenges.0.title", "Desafio de Rust")
        .equals("challenges.0.courseTitle", "Curso de Rust")
        .equals("challenges.0.done", false);

    app.get(format!("/challenges/{}", challenge.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Show")
        .equals("challenge.id", challenge.id)
        .equals(
            "challenge.bodyHtml",
            "<h1>Enunciado</h1>\n<p>Implementa <code>main</code>.</p>\n<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>\n",
        )
        .equals("challenge.attachments.0.label", "Ficheiro")
        .equals("challenge.attachments.0.url", "https://example.com/f.pdf")
        .equals("challenge.done", false);

    Ok(())
}

#[laravel::test]
async fn students_mark_challenges_done_and_only_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let ana = User::factory().student().create().await?;
    let bruno = User::factory().student().create().await?;
    let (course, _module) = course_with_module("Curso", true).await?;

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({ "title": "Desafio", "body": "Enunciado", "course_id": course.id }))
        .await
        .assert_redirect_to("/challenges");
    let challenge = Challenge::first_where(Challenge::title.eq("Desafio"))
        .await?
        .expect("challenge was created");

    app.post(format!("/challenges/{}/complete", challenge.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_json_path("challengeId", challenge.id)
        .assert_json_path("done", true);
    app.post(format!("/challenges/{}/complete", challenge.id))
        .acting_as(&ana)
        .await
        .assert_ok();
    assert_eq!(
        ChallengeCompletion::query()
            .filter(ChallengeCompletion::user_id.eq(ana.id))
            .count()
            .await?,
        1
    );

    app.get("/challenges?state=done")
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Index")
        .has_count("challenges", 1)
        .equals("challenges.0.done", true)
        .equals("filters.state", "done");

    app.get("/challenges?state=todo")
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Index")
        .has_count("challenges", 0);

    app.get(format!("/challenges/{}", challenge.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Show")
        .equals("challenge.done", true);

    app.get("/challenges")
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Index")
        .has_count("challenges", 1)
        .equals("challenges.0.done", false);
    app.get(format!("/challenges/{}", challenge.id))
        .acting_as(&bruno)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Show")
        .equals("challenge.done", false);

    app.delete(format!("/challenges/{}/complete", challenge.id))
        .acting_as(&ana)
        .await
        .assert_ok()
        .assert_json_path("done", false);
    assert_eq!(
        ChallengeCompletion::query()
            .filter(ChallengeCompletion::user_id.eq(ana.id))
            .count()
            .await?,
        0
    );

    app.put(format!("/challenges/{}/completion", challenge.id))
        .acting_as(&ana)
        .json(json!({ "done": true }))
        .await
        .assert_ok()
        .assert_json_path("done", true);
    app.put(format!("/challenges/{}/completion", challenge.id))
        .acting_as(&ana)
        .json(json!({ "done": false }))
        .await
        .assert_ok()
        .assert_json_path("done", false);

    Ok(())
}

#[laravel::test]
async fn internal_attachment_urls_are_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (course, _module) = course_with_module("Curso", true).await?;

    for url in [
        "http://localhost/f.pdf",
        "http://127.0.0.1/f.pdf",
        "http://169.254.169.254/latest",
        "ftp://example.com/f.pdf",
        "/\\evil.example/f.pdf",
    ] {
        app.post("/challenges")
            .acting_as(&admin)
            .json(json!({
                "title": "Desafio recusado",
                "body": "Enunciado",
                "course_id": course.id,
                "attachments": [{ "label": "Ficheiro", "url": url }]
            }))
            .await
            .assert_unprocessable();
    }
    assert!(
        Challenge::first_where(Challenge::title.eq("Desafio recusado"))
            .await?
            .is_none()
    );

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({
            "title": "Desafio sem alvo",
            "body": "Enunciado"
        }))
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test]
async fn long_attachment_urls_are_stored(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let (course, _module) = course_with_module("Curso", true).await?;
    let url = format!("https://example.com/{}", "a".repeat(400));

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({
            "title": "Desafio com anexo longo",
            "body": "Enunciado",
            "course_id": course.id,
            "attachments": [{ "label": "Longo", "url": url }]
        }))
        .await
        .assert_redirect_to("/challenges");

    let challenge = Challenge::first_where(Challenge::title.eq("Desafio com anexo longo"))
        .await?
        .expect("challenge was created");
    let attachment = ChallengeAttachment::first_where(ChallengeAttachment::challenge_id.eq(challenge.id))
        .await?
        .expect("attachment was created");
    assert_eq!(attachment.url, url);

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_challenges_and_drafts_are_hidden(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;
    let (course, module) = course_with_module("Curso", true).await?;
    let (draft, _draft_module) = course_with_module("Rascunho", false).await?;

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({
            "title": "Desafio",
            "body": "Enunciado",
            "module_id": module.id,
            "attachments": [{ "label": "Ficheiro", "url": "/files/f.pdf" }]
        }))
        .await
        .assert_redirect_to("/challenges");
    let challenge = Challenge::first_where(Challenge::title.eq("Desafio"))
        .await?
        .expect("challenge was created");
    assert_eq!(challenge.course_id, course.id);
    assert_eq!(challenge.module_id, Some(module.id));

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({ "title": "Rascunho", "body": "Enunciado", "course_id": draft.id }))
        .await
        .assert_redirect_to("/challenges");
    let hidden = Challenge::first_where(Challenge::title.eq("Rascunho"))
        .await?
        .expect("draft challenge was created");

    app.get("/challenges")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("challenges/Index")
        .has_count("challenges", 1)
        .equals("challenges.0.id", challenge.id);
    app.get(format!("/challenges/{}", hidden.id))
        .acting_as(&student)
        .await
        .assert_not_found();

    app.get("/challenges/create")
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.post("/challenges")
        .acting_as(&student)
        .json(json!({ "title": "Novo", "body": "x", "course_id": course.id }))
        .await
        .assert_forbidden();
    app.put(format!("/challenges/{}", challenge.id))
        .acting_as(&student)
        .json(json!({ "title": "Alterado", "body": "x", "course_id": course.id }))
        .await
        .assert_forbidden();
    app.delete(format!("/challenges/{}", challenge.id))
        .acting_as(&student)
        .await
        .assert_forbidden();

    app.put(format!("/challenges/{}", challenge.id))
        .acting_as(&admin)
        .json(json!({
            "title": "Desafio actualizado",
            "body": "Novo enunciado",
            "course_id": course.id,
            "attachments": [{ "label": "Outro", "url": "https://example.org/f.pdf" }]
        }))
        .await
        .assert_redirect_to("/challenges");
    let updated = Challenge::find(challenge.id).await?.expect("challenge exists");
    assert_eq!(updated.title, "Desafio actualizado");
    assert_eq!(updated.module_id, None);
    let attachments = ChallengeAttachment::query()
        .filter(ChallengeAttachment::challenge_id.eq(challenge.id))
        .get()
        .await?;
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0].label, "Outro");

    app.post(format!("/challenges/{}/complete", challenge.id))
        .acting_as(&student)
        .await
        .assert_ok();

    app.delete(format!("/challenges/{}", challenge.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/challenges");
    assert!(Challenge::find(challenge.id).await?.is_none());
    assert!(
        ChallengeAttachment::query()
            .filter(ChallengeAttachment::challenge_id.eq(challenge.id))
            .get()
            .await?
            .is_empty()
    );
    assert_eq!(
        ChallengeCompletion::query()
            .filter(ChallengeCompletion::challenge_id.eq(challenge.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn simultaneous_completions_create_one_row(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;
    let (course, _module) = course_with_module("Curso", true).await?;

    app.post("/challenges")
        .acting_as(&admin)
        .json(json!({ "title": "Desafio", "body": "Enunciado", "course_id": course.id }))
        .await
        .assert_redirect_to("/challenges");
    let challenge = Challenge::first_where(Challenge::title.eq("Desafio"))
        .await?
        .expect("challenge was created");

    let (first, second) = tokio::join!(
        complete_challenge(&app, &student, challenge.id),
        complete_challenge(&app, &student, challenge.id)
    );

    first.assert_ok().assert_json_path("done", true);
    second.assert_ok().assert_json_path("done", true);
    assert_eq!(
        ChallengeCompletion::query()
            .filter(ChallengeCompletion::user_id.eq(student.id))
            .count()
            .await?,
        1
    );

    Ok(())
}
