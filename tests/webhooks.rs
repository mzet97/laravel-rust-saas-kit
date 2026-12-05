#![cfg(feature = "pro")]
use laravel::http::client;
use laravel::testing::prelude::*;

use app::models::{User, WebhookDelivery};
use app::support::webhooks;

#[test]
fn ssrf_destinations_are_rejected() {
    for url in [
        "http://127.0.0.1/hook",
        "http://localhost:8000/hook",
        "https://169.254.169.254/latest/meta-data",
        "http://10.0.0.5/hook",
        "http://192.168.1.10/hook",
        "http://[::1]/hook",
        "http://[fd00::1]/hook",
        "http://[fe80::1]/hook",
        "http://[::ffff:127.0.0.1]/hook",
        "http://100.64.0.1/hook",
        "http://192.0.2.1/hook",
        "ftp://example.com/hook",
        "https://testuser@hooks.example.com/receive",
        "https://service.local/hook",
    ] {
        assert!(webhooks::validate_destination(url).is_err(), "{url} must be rejected");
    }

    assert!(webhooks::validate_destination("https://hooks.example.com/receive").is_ok());
    assert!(webhooks::validate_destination("http://hooks.example.com/receive").is_err());
}

#[test]
fn signatures_cover_timestamp_and_payload() {
    let a = webhooks::sign("whsec_test", 1_700_000_000, "{\"id\":1}");
    let b = webhooks::sign("whsec_test", 1_700_000_001, "{\"id\":1}");
    let c = webhooks::sign("whsec_other", 1_700_000_000, "{\"id\":1}");
    assert_ne!(a, b);
    assert_ne!(a, c);
    assert_eq!(a.len(), 64);
}

#[laravel::test]
async fn creating_a_project_delivers_a_signed_webhook(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let owner = User::factory().create().await?;

    let created = app
        .post("/api/v1/webhooks")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "url": "https://8.8.8.8/receive", "events": "project.created" }))
        .await;
    created.assert_ok();
    let signing_secret = created.json()["secret"].as_str().unwrap().to_string();
    assert!(signing_secret.starts_with("whsec_"));

    let endpoints = app::models::WebhookEndpoint::query().get().await?;
    assert_eq!(endpoints.len(), 1);
    assert_ne!(endpoints[0].secret_encrypted, signing_secret);
    assert_eq!(
        laravel::crypt::decrypt_string(&endpoints[0].secret_encrypted)?,
        signing_secret
    );

    let listed = app
        .get("/api/v1/webhooks")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .await;
    listed.assert_ok();
    assert!(listed.json()[0].get("secret").is_none());

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "name": "Hooked Project" }))
        .await
        .assert_ok();

    // Sync test queue: the delivery job already ran against the fake client.
    let deliveries = WebhookDelivery::query().get().await?;
    assert_eq!(deliveries.len(), 1);
    assert_eq!(deliveries[0].status, "delivered");
    assert_eq!(deliveries[0].response_code, Some(200));

    http.assert_sent(|request| {
        request
            .header("x-kit-signature")
            .is_some_and(|value| value.starts_with("t="))
            && request.header("x-kit-event") == Some("project.created")
            && request.url().contains("8.8.8.8")
    });

    Ok(())
}

#[laravel::test]
async fn internal_webhook_urls_are_rejected_at_creation(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/api/v1/webhooks")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "url": "http://169.254.169.254/hook" }))
        .await
        .assert_unprocessable();

    Ok(())
}
