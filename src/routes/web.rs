use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    activity, ai_key, challenges, courses, history, lesson_playback, lesson_progress, lessons, modules, notes,
    passwords, profile, projects, ratings, registration, sessions, settings, student_reactivations, students, uploads,
    welcome,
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
        route.get("/api/me/ai-key", ai_key::show);
        route
            .put("/api/me/ai-key", ai_key::store)
            .middleware(Throttle::per_minute(5).bucket("ai-key"));
        route.delete("/api/me/ai-key", ai_key::destroy);
        route.get("/activity", activity::show);
        route.get("/history", history::index);
        route.get("/challenges", challenges::index);
        route.get("/challenges/create", challenges::create);
        route.post("/challenges", challenges::store);
        route.get("/challenges/{challenge}", challenges::show);
        route.get("/challenges/{challenge}/edit", challenges::edit);
        route.put("/challenges/{challenge}", challenges::update);
        route.patch("/challenges/{challenge}", challenges::update);
        route.delete("/challenges/{challenge}", challenges::destroy);
        route.post("/challenges/{challenge}/complete", challenges::complete);
        route.delete("/challenges/{challenge}/complete", challenges::uncomplete);
        route.put("/challenges/{challenge}/completion", challenges::set_completion);
        route.get("/projects", projects::index);
        route.get("/projects/create", projects::create);
        route.post("/projects", projects::store);
        route.get("/projects/{project}", projects::show);
        route.get("/projects/{project}/edit", projects::edit);
        route.put("/projects/{project}", projects::update);
        route.patch("/projects/{project}", projects::update);
        route.delete("/projects/{project}", projects::destroy);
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
        route.get("/courses", courses::index);
        route.get("/courses/create", courses::create);
        route.get("/courses/recommended", ratings::recommendations);
        route.get("/recommendations", ratings::recommendations);
        route.post("/courses", courses::store);
        route.get("/courses/{course}", courses::show);
        route.get("/courses/{course}/ratings", ratings::show);
        route.post("/courses/{course}/ratings", ratings::rate);
        route.put("/courses/{course}/rating", ratings::rate);
        route.patch("/courses/{course}/rating", ratings::rate);
        route.delete("/courses/{course}/rating", ratings::destroy);
        route.get("/courses/{course}/edit", courses::edit);
        route.put("/courses/{course}", courses::update);
        route.delete("/courses/{course}", courses::destroy);
        route.get("/courses/{course}/modules", modules::index);
        route.get("/courses/{course}/modules/create", modules::create);
        route.post("/courses/{course}/modules", modules::store);
        route.put("/courses/{course}/modules/reorder", modules::reorder);
        route.get("/modules/{module}/edit", modules::edit);
        route.put("/modules/{module}", modules::update);
        route.delete("/modules/{module}", modules::destroy);
        route.get("/modules/{module}/lessons", lessons::index);
        route.get("/modules/{module}/lessons/create", lessons::create);
        route.post("/modules/{module}/lessons", lessons::store);
        route.put("/modules/{module}/lessons/reorder", lessons::reorder);
        route.get("/lessons/{lesson}/edit", lessons::edit);
        route.put("/lessons/{lesson}", lessons::update);
        route.delete("/lessons/{lesson}", lessons::destroy);
        route.get("/lessons/{lesson}/progress", lesson_progress::show);
        route.put("/lessons/{lesson}/progress", lesson_progress::update);
        route.patch("/lessons/{lesson}/progress", lesson_progress::update);
        route.get("/lessons/{lesson}/playback", lesson_playback::show);
        route.get("/lessons/{lesson}/playback/playlist", lesson_playback::playlist);
        route.get("/notes", notes::index);
        route.get("/lessons/{lesson}/notes", notes::lesson_index);
        route.post("/lessons/{lesson}/notes", notes::store);
        route.put("/notes/{note}", notes::update);
        route.patch("/notes/{note}", notes::update);
        route.delete("/notes/{note}", notes::destroy);
        route.post("/lessons/{lesson}/uploads", uploads::store);
        route.get("/uploads/{upload}", uploads::show);
        route.patch("/uploads/{upload}", uploads::update);
        route.put("/uploads/{upload}", uploads::update);
        route.delete("/uploads/{upload}", uploads::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
