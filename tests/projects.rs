use app::models::{Project, ProjectLink, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_projects(app: Application) {
    app.get("/projects").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn admin_creates_a_project_with_cover_markdown_and_public_links(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    let description =
        "# Bem-vindo\n\nOlá **mundo** com `código`.\n\n<script>alert('x')</script>\n\n[x](javascript:void)";
    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto exemplo",
            "cover_url": "https://cdn.example.com/cover.png",
            "description": description,
            "links": [
                { "label": "Site", "url": "https://example.com/curso" },
                { "label": "Repositório", "url": "https://github.com/example/projecto" }
            ]
        }))
        .await
        .assert_redirect_to("/projects");

    let project = Project::first_where(Project::title.eq("Projecto exemplo"))
        .await?
        .expect("project was created");
    let links = ProjectLink::query()
        .filter(ProjectLink::project_id.eq(project.id))
        .order_by(ProjectLink::position.asc())
        .get()
        .await?;
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].url, "https://example.com/curso");
    assert_eq!(links[0].icon.as_deref(), Some("https://example.com/favicon.ico"));

    app.get("/projects")
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("projects/Index")
        .has_count("projects", 1)
        .equals("projects.0.id", project.id)
        .equals("projects.0.title", "Projecto exemplo")
        .equals("projects.0.coverUrl", "https://cdn.example.com/cover.png")
        .equals("projects.0.links.0.label", "Site")
        .equals("projects.0.links.0.icon", "https://example.com/favicon.ico");

    app.get(format!("/projects/{}", project.id))
        .acting_as(&student)
        .await
        .assert_ok()
        .assert_inertia()
        .component("projects/Show")
        .equals("project.id", project.id)
        .equals("project.title", "Projecto exemplo")
        .equals("project.coverUrl", "https://cdn.example.com/cover.png")
        .equals(
            "project.descriptionHtml",
            "<h1>Bem-vindo</h1>\n<p>Olá <strong>mundo</strong> com <code>código</code>.</p>\n<p>&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;</p>\n<p>x</p>\n",
        )
        .equals("project.links.0.label", "Site")
        .equals("project.links.0.url", "https://example.com/curso")
        .equals("project.links.0.icon", "https://example.com/favicon.ico");

    Ok(())
}

#[laravel::test]
async fn internal_and_unsupported_link_urls_are_refused(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let internal_urls = [
        "http://localhost/admin",
        "http://127.0.0.1/admin",
        "http://10.0.0.1/admin",
        "http://192.168.1.1/admin",
        "http://169.254.169.254/latest/meta-data",
        "http://[::1]/admin",
        "http://[::ffff:127.0.0.1]/admin",
        "http://[::127.0.0.1]/admin",
        "http://[::192.168.1.1]/admin",
        "http://[::ffff:0:127.0.0.1]/admin",
        "http://[64:ff9b::127.0.0.1]/admin",
        "http://[fec0::1]/admin",
        "http://[2001:db8::1]/admin",
        "http://[example.com]/admin",
        "http://example.com:99999/",
        "http://127.1/admin",
        "http://0177.0.0.1/admin",
        "http://0x7f.0.0.1/admin",
        "http://intranet/admin",
        "http://servico.local/admin",
        "ftp://example.com/file",
        "javascript:alert(1)",
    ];

    for url in internal_urls {
        app.post("/projects")
            .acting_as(&admin)
            .json(json!({
                "title": "Projecto recusado",
                "description": "",
                "links": [{ "label": "Interno", "url": url }]
            }))
            .await
            .assert_unprocessable();
    }

    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto recusado",
            "cover_url": "http://127.0.0.1/capa.png",
            "description": "",
            "links": []
        }))
        .await
        .assert_unprocessable();

    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto recusado",
            "cover_url": "/\\evil.example/capa.png",
            "description": "",
            "links": []
        }))
        .await
        .assert_unprocessable();

    assert!(
        Project::first_where(Project::title.eq("Projecto recusado"))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn only_admins_can_manage_projects(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let student = User::factory().student().create().await?;

    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto",
            "description": "Descrição inicial",
            "links": [{ "label": "Site", "url": "https://example.com" }]
        }))
        .await
        .assert_redirect_to("/projects");
    let project = Project::first_where(Project::title.eq("Projecto"))
        .await?
        .expect("project was created");

    app.get("/projects/create").acting_as(&student).await.assert_forbidden();
    app.post("/projects")
        .acting_as(&student)
        .json(json!({ "title": "Outro", "description": "" }))
        .await
        .assert_forbidden();
    app.get(format!("/projects/{}/edit", project.id))
        .acting_as(&student)
        .await
        .assert_forbidden();
    app.put(format!("/projects/{}", project.id))
        .acting_as(&student)
        .json(json!({ "title": "Alterado", "description": "" }))
        .await
        .assert_forbidden();
    app.delete(format!("/projects/{}", project.id))
        .acting_as(&student)
        .await
        .assert_forbidden();

    app.put(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto actualizado",
            "cover_url": "/covers/projecto.png",
            "description": "Descrição **nova**",
            "links": [{ "label": "Novo site", "url": "https://example.org/docs" }]
        }))
        .await
        .assert_redirect_to("/projects");

    let updated = Project::find(project.id).await?.expect("project exists");
    assert_eq!(updated.title, "Projecto actualizado");
    assert_eq!(updated.cover_url.as_deref(), Some("/covers/projecto.png"));
    let links = ProjectLink::query()
        .filter(ProjectLink::project_id.eq(project.id))
        .get()
        .await?;
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].label, "Novo site");
    assert_eq!(links[0].url, "https://example.org/docs");

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/projects");
    assert!(Project::find(project.id).await?.is_none());
    assert!(
        ProjectLink::query()
            .filter(ProjectLink::project_id.eq(project.id))
            .get()
            .await?
            .is_empty()
    );

    Ok(())
}

#[laravel::test]
async fn long_public_urls_are_stored(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let url = format!("https://example.com/{}", "a".repeat(400));
    let cover = format!("https://cdn.example.com/{}", "b".repeat(400));

    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto com URLs longas",
            "cover_url": cover,
            "description": "Descrição",
            "links": [{ "label": "Longo", "url": url }]
        }))
        .await
        .assert_redirect_to("/projects");

    let project = Project::first_where(Project::title.eq("Projecto com URLs longas"))
        .await?
        .expect("project was created");
    assert_eq!(project.cover_url.as_deref(), Some(cover.as_str()));
    let link = ProjectLink::first_where(ProjectLink::project_id.eq(project.id))
        .await?
        .expect("link was created");
    assert_eq!(link.url, url);

    Ok(())
}

#[laravel::test]
async fn public_ipv6_links_are_accepted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/projects")
        .acting_as(&admin)
        .json(json!({
            "title": "Projecto IPv6",
            "description": "Descrição",
            "links": [{ "label": "Site", "url": "https://[2606:4700:4700::1111]/docs" }]
        }))
        .await
        .assert_redirect_to("/projects");

    let project = Project::first_where(Project::title.eq("Projecto IPv6"))
        .await?
        .expect("project was created");
    let link = ProjectLink::first_where(ProjectLink::project_id.eq(project.id))
        .await?
        .expect("link was created");
    assert_eq!(link.url, "https://[2606:4700:4700::1111]/docs");
    assert_eq!(link.icon.as_deref(), Some("https://[2606:4700:4700::1111]/favicon.ico"));

    Ok(())
}
