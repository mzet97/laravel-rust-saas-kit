use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{billing, invitations, projects};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/v1/projects", projects::api_index);
        route.post("/v1/projects", projects::api_store);
        route.post("/v1/organizations/{organization}/invitations", invitations::store);
        route.get("/v1/billing/subscription", billing::show_subscription);
        route.post("/v1/billing/subscribe", billing::subscribe);
        route.post("/v1/billing/cancel", billing::cancel);
    });
}
