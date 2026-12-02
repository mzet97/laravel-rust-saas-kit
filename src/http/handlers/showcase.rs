use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::features;
use crate::models::User;
use crate::support::catalog;

/// Public showcase of every framework capability, grouped by edition,
/// with honest status (available only when implemented + tested).
pub async fn features_page(auth: Auth<User>) -> laravel::Result<Page> {
    let capabilities = catalog::catalog();

    // Live framework demo: resolve native feature flags for the visitor.
    let flag_states = match auth.user().await? {
        Some(user) => Some(json!({
            "early_access": user.features().active(features::early_access).await?,
            "beta_workflows": user.features().active(features::beta_workflows).await?,
        })),
        None => None,
    };

    Ok(inertia::render("Features", props! { capabilities, flag_states }))
}

pub async fn docs_page() -> Page {
    inertia::render("Docs/Index", props! {})
}

pub async fn api_capabilities() -> Json<serde_json::Value> {
    Json(json!({ "capabilities": catalog::catalog() }))
}
