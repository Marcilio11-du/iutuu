use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::worker_jobs;
use crate::http::middleware::require_worker_token;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(require_worker_token).group(|route| {
        route.post("/worker/jobs/claim", worker_jobs::claim);
        route.post("/worker/jobs/{processing_job}/progress", worker_jobs::progress);
        route.post("/worker/jobs/{processing_job}/complete", worker_jobs::complete);
        route.post("/worker/jobs/{processing_job}/fail", worker_jobs::fail);
    });
}
