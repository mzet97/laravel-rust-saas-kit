use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, require_mfa, security_headers};
use crate::models::User;
use crate::routes;

/// Configure.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Restrict trusted proxies via `TRUSTED_PROXIES` (comma-separated IPs/CIDRs
            // or `"*"` for dynamic TLS-terminating platforms such as Cloud Run).
            let proxies: Vec<String> = std::env::var("TRUSTED_PROXIES")
                .unwrap_or_else(|_| "*".to_string())
                .split(',')
                .map(|entry| entry.trim().to_string())
                .filter(|entry| !entry.is_empty())
                .collect();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(security_headers)
                    .append(require_mfa);
            });
        })
}

/// Create.
pub fn create() -> Application {
    configure().create()
}
