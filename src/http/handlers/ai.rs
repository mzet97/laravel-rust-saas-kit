use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::metering;
use crate::models::User;
use crate::support::ai;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
pub struct ChatRequest {
    #[validate(required, max_length(8000))]
    pub message: String,
}

async fn run_chat(user: &User, message: &str, idempotency_key: &str) -> laravel::Result<serde_json::Value> {
    let tenant = TenantContext::initial_for_user(user).await?;

    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
    let provider = match ai::configured_provider(&app_env) {
        Ok(provider) => provider,
        Err(reason) => laravel::abort!(503, "{}", reason),
    };

    // Meter before calling the provider: quota rejection costs nothing.
    let estimate = ((message.len() as i64) / 4).max(1) + 16;
    metering::consume(tenant.organization.id, "ai.tokens.monthly", estimate, idempotency_key).await?;

    let completion = provider.complete(message).await?;

    Ok(json!({
        "reply": completion.text,
        "tokens_used": completion.tokens,
        "provider": provider.name(),
    }))
}

pub async fn api_chat(
    user: Authenticated<User>,
    form: laravel::validation::ValidRequest<ChatRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = form.into_parts();
    let idempotency_key = request
        .header("idempotency-key")
        .map(str::to_string)
        .unwrap_or_else(|| laravel::str::random(32));

    Ok(Json(run_chat(&user, &input.message, &idempotency_key).await?))
}

pub async fn playground(user: Authenticated<User>) -> laravel::Result<Page> {
    let _ = &user;
    Ok(inertia::render(
        "Ai/Playground",
        props! { "reply" => Option::<String>::None, "provider" => Option::<String>::None },
    ))
}

pub async fn playground_chat(user: Authenticated<User>, Valid(input): Valid<ChatRequest>) -> laravel::Result<Page> {
    let result = run_chat(&user, &input.message, &laravel::str::random(32)).await?;

    Ok(inertia::render(
        "Ai/Playground",
        props! {
            "reply" => result["reply"].as_str().unwrap_or_default(),
            "provider" => result["provider"].as_str().unwrap_or_default(),
        },
    ))
}
