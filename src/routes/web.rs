use laravel::prelude::*;

use laravel::auth::RedirectIfAuthenticated;

use crate::http::handlers::{
    admin, ai, auth, dashboard, health, invitations, organizations, passwords, profile, projects, showcase,
    verification, welcome,
};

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
    route.get("/verify-email", verification::notice);
    route.post("/verify-email", verification::resend);
    route.get("/verify-email/{id}/{hash}", verification::verify);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });
    route.get("/dashboard", dashboard::show);
    route.get("/profile", profile::show);
    route.get("/ai", ai::playground);
    route.post("/ai", ai::playground_chat);
    route.post("/profile", profile::update);
    route.post("/profile/password", profile::update_password);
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
