#![cfg(feature = "pro")]
use laravel::testing::prelude::*;

use app::actions::metering;
use app::models::User;
use app::support::ai;

#[test]
fn fake_provider_is_forbidden_in_production() {
    assert!(ai::configured_provider("production").is_err());
    assert!(ai::configured_provider("local").is_ok());
}

#[laravel::test]
async fn chat_answers_via_fake_provider_and_meters_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/ai/chat")
        .acting_as(&user)
        .json(json!({ "message": "Hello gateway" }))
        .await
        .assert_ok()
        .assert_json(json!({ "provider": "fake" }));

    let organization = app::actions::tenancy::ensure_initial_organization(&user).await?;
    let used = metering::used_in_period(organization.id, "ai.tokens.monthly", &metering::current_period()).await?;
    assert!(used > 0);

    app.get("/ai").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_chat(app: Application) {
    app.post("/api/v1/ai/chat")
        .json(json!({ "message": "hi" }))
        .await
        .assert_unauthorized();
}
