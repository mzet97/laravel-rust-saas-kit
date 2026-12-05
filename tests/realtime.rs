#![cfg(feature = "pro")]
use laravel::model::create;
use laravel::testing::prelude::*;

use app::actions::tenancy;
use app::models::User;

#[laravel::test]
async fn organization_channels_require_membership(app: Application) -> laravel::Result<()> {
    let owner = create!(User::factory() { password: "password" }).await?;
    let outsider = create!(User::factory() { password: "password" }).await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;
    let channel = format!("private-organizations.{}", organization.id);

    app.post("/broadcasting/auth")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .form([("socket_id", "123.456"), ("channel_name", channel.as_str())])
        .await
        .assert_ok();

    app.post("/broadcasting/auth")
        .acting_as(&outsider)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .form([("socket_id", "123.456"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    // Guests are denied without reaching the callback.
    app.post("/broadcasting/auth")
        .form([("socket_id", "123.456"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn user_channels_are_self_only(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let other = create!(User::factory() { password: "password" }).await?;

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .form([
            ("socket_id", "123.456"),
            ("channel_name", format!("private-users.{}", user.id).as_str()),
        ])
        .await
        .assert_ok();

    app.post("/broadcasting/auth")
        .acting_as(&other)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .form([
            ("socket_id", "123.456"),
            ("channel_name", format!("private-users.{}", user.id).as_str()),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn users_cannot_subscribe_before_mfa_verification(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_redirect_to("/mfa/setup").assert_guest();

    app.post("/broadcasting/auth")
        .with_cookies_from(&login)
        .form([
            ("socket_id", "123.456"),
            ("channel_name", format!("private-users.{}", user.id).as_str()),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn project_creation_broadcasts_to_the_organization_channel(app: Application) -> laravel::Result<()> {
    let broadcasts = laravel::broadcast::fake();
    let owner = User::factory().create().await?;
    let organization = tenancy::ensure_initial_organization(&owner).await?;

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .with_session(serde_json::json!({"mfa.verified": true}))
        .json(json!({ "name": "Broadcasted Project" }))
        .await
        .assert_ok();

    broadcasts.assert_broadcasted_where::<app::events::ProjectCreated>(|event| {
        event.channels == [format!("private-organizations.{}", organization.id)]
            && event.payload["name"] == "Broadcasted Project"
    });

    Ok(())
}
