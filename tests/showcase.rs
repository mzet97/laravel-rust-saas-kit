use laravel::testing::prelude::*;

#[laravel::test]
async fn features_and_docs_pages_render_for_guests(app: Application) {
    app.get("/features").await.assert_ok();
    app.get("/docs").await.assert_ok();
}

#[laravel::test]
async fn capabilities_api_lists_every_capability_with_honest_status(app: Application) {
    app.get("/api/capabilities")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "name": "Durable Workflows", "status": "available" }))
        .assert_json_fragment(json!({ "name": "Payments (Stripe / Asaas)", "status": "planned" }))
        .assert_json_fragment(json!({ "edition": "Community" }))
        .assert_json_fragment(json!({ "edition": "Pro" }));
}
