use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    passwords, profile, registration, sessions, settings, student_reactivations, students, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registration::create);
        route
            .post("/register", registration::store)
            .middleware(Throttle::per_minute(5).bucket("register"));
        route.get("/forgot-password", passwords::show_forgot_password);
        route
            .post("/forgot-password", passwords::send_reset_link)
            .middleware(Throttle::per_minute(5).bucket("forgot-password"));
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.get("/settings", settings::show);
        route.put("/settings", settings::update);
        route.get("/students", students::index);
        route.get("/students/create", students::create);
        route.post("/students", students::store);
        route.get("/students/{user}/edit", students::edit);
        route.put("/students/{user}", students::update);
        route.delete("/students/{user}", students::destroy);
        route.post("/students/{user}/reactivations", student_reactivations::store);
    });

    route.fallback(async || laravel::abort(404));
}
