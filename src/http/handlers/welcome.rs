use laravel::inertia::{self, Page, props};

use crate::support::catalog;

/// Show.
pub async fn show() -> Page {
    let capabilities = catalog::catalog();
    let available = capabilities.iter().filter(|c| c.status == "available").count();

    let demo_url = laravel::config()
        .section::<crate::config::services::Site>()
        .demo_url
        .clone()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| "https://nexus-service-owd2wt6pnq-uc.a.run.app/login".to_string());

    let gumroad_url = laravel::config()
        .section::<crate::config::services::Commerce>()
        .gumroad_url
        .clone()
        .filter(|url| !url.trim().is_empty());

    inertia::render(
        "Welcome",
        props! {
            laravelVersion => laravel::VERSION,
            "capability_total" => capabilities.len(),
            "capability_available" => available,
            "gumroad_url" => gumroad_url,
            "demo_url" => demo_url,
        },
    )
}
