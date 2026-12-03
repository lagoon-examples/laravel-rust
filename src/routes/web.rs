use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{job_runs, status, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/status", status::show);
    route.post("/job-runs", job_runs::store);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
