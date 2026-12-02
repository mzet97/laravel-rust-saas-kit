use laravel::prelude::*;

use crate::http::handlers::{health, projects, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/health/live", health::live);
    route.get("/health/ready", health::ready);
    route.get("/projects", projects::index);
    route.post("/projects", projects::store);
    route.delete("/projects/{project}", projects::destroy);

    route.fallback(async || laravel::abort(404));
}
