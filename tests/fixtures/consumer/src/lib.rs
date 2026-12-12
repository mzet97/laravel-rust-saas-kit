use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};

laravel::db::migrations!(fn host_migrations = "database/migrations");

struct Host;

impl ServiceProvider for Host {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(host_migrations());
        app.routing().web(|routes| {
            routes.get("/host", host_scope);
        });
    }
}

pub fn configure() -> ApplicationBuilder {
    laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(saas_kit::SaaSKitProvider);
            providers.add(Host);
        })
        .with_auth(|auth, _| saas_kit::configure_auth(auth))
}

async fn host_scope(
    laravel::auth::Authenticated(user): laravel::auth::Authenticated<saas_kit::models::User>,
    session: laravel::prelude::Session,
) -> laravel::Result<String> {
    let scope = saas_kit::support::tenancy::TenantContext::from_session_for_write(&user, &session).await?;
    Ok(scope.organization.slug)
}
