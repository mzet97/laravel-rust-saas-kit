use laravel::prelude::*;

use crate::http::handlers::{admin, auth, dashboard, health, invitations, organizations, projects, showcase, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/features", showcase::features_page);
    route.get("/docs", showcase::docs_index);
    route.get("/docs/{slug}", showcase::docs_show);
    route.get("/health/live", health::live);
    route.get("/health/ready", health::ready);
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);
    route.get("/register", auth::show_register);
    route.post("/register", auth::register);
    route.post("/logout", auth::logout);
    route.get("/dashboard", dashboard::show);
    route.get("/organizations", organizations::index);
    route.post("/organizations", organizations::store);
    route.post("/organizations/{organization}/switch", organizations::switch);
    route.get("/projects", projects::index);
    route.post("/projects", projects::store);
    route.delete("/projects/{project}", projects::destroy);
    route.post("/invitations/{token}/accept", invitations::accept);
    route.get("/admin", admin::overview);
    route.get("/admin/audit", admin::audit);

    route.fallback(async || laravel::abort(404));
}
