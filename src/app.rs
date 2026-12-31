use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, detect_revoked_session, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .booted(async |app| -> laravel::Result<()> {
            let config = app.config();

            if config.session.driver != laravel::config::session::Driver::Database
                && config.app.env != laravel::config::app::Environment::Testing
            {
                tracing::warn!(
                    "SESSION_DRIVER não é `database`: o limite de duas sessões activas por conta não é aplicado."
                );
            }

            Ok(())
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_services(|app| {
            app.singleton(|app| async move {
                let config = app.config().section::<crate::config::services::R2>();
                crate::services::r2::R2Multipart::from_config(config)
            });
            app.singleton_as(|_app| async move { crate::services::assistant::from_config() });
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // cloudflared is the only proxy in front of the app on the private compose network.
            middleware.trust_proxies(["*"]).web(|web| {
                web.append(detect_revoked_session)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
