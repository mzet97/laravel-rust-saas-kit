#![cfg(feature = "pro")]

use hmac::{Hmac, KeyInit, Mac};
use laravel::model::create;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

use app::actions::tenancy;
use app::http::handlers::organizations::ACTIVE_ORGANIZATION_KEY;
use app::models::organization::roles;
use app::models::{
    ApiKey, IncomingWebhookEvent, Organization, OrganizationInvitation, OrganizationMembership, Project, Subscription,
    User,
};

const SECRET: &str = "whsec_test_secret";

fn sign_stripe(payload: &str) -> String {
    let timestamp = laravel::now().timestamp().as_second();
    let mut mac = Hmac::<Sha256>::new_from_slice(SECRET.as_bytes()).unwrap();
    mac.update(format!("{timestamp}.{payload}").as_bytes());
    format!("t={timestamp},v1={}", hex::encode(mac.finalize().into_bytes()))
}

#[laravel::test]
async fn demo_seeder_never_grants_platform_admin(_app: Application) -> laravel::Result<()> {
    // SAFETY: local test environment enables the demo seeder deterministically.
    unsafe { std::env::set_var("DEMO_MODE", "true") };

    app::seeders::database().await?;

    let demo = User::first_where(User::email.eq("demo@example.com"))
        .await?
        .expect("demo user should be seeded");
    assert!(
        !demo.is_platform_admin,
        "demo account must never have is_platform_admin = true"
    );

    Ok(())
}

#[laravel::test]
async fn web_writes_honor_active_session_organization_and_fail_closed_on_revocation(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let org_a = tenancy::ensure_initial_organization(&user).await?;

    let org_b = create!(Organization {
        name: "Org B",
        slug: format!("org-b-{}", laravel::str::random(6).to_lowercase()),
        owner: &user,
    })
    .await?;
    let membership_b = create!(OrganizationMembership {
        organization: &org_b,
        user: &user,
        role: roles::OWNER,
    })
    .await?;

    // Writing with active_organization_id = org_b writes to Org B, never Org A.
    app.post("/projects")
        .acting_as(&user)
        .with_session(json!({
            "mfa.verified": true,
            ACTIVE_ORGANIZATION_KEY: org_b.id,
        }))
        .json(json!({ "name": "Org B Project", "description": "Scoped correctly" }))
        .await
        .assert_redirect();

    let org_a_count = Project::query()
        .filter(Project::organization_id.eq(org_a.id))
        .count()
        .await?;
    let org_b_projects = Project::query()
        .filter(Project::organization_id.eq(org_b.id))
        .get()
        .await?;
    assert_eq!(org_a_count, 0);
    assert_eq!(org_b_projects.len(), 1);
    assert_eq!(org_b_projects[0].name, "Org B Project");

    // Revoking Org B membership while the session still references Org B fails closed (403)
    // instead of silently falling back to Org A.
    membership_b.delete().await?;

    app.post("/projects")
        .acting_as(&user)
        .with_session(json!({
            "mfa.verified": true,
            ACTIVE_ORGANIZATION_KEY: org_b.id,
        }))
        .json(json!({ "name": "Should Not Fallback", "description": "Fail closed" }))
        .await
        .assert_forbidden();

    let org_a_count_after = Project::query()
        .filter(Project::organization_id.eq(org_a.id))
        .count()
        .await?;
    assert_eq!(org_a_count_after, 0);

    Ok(())
}

#[laravel::test]
async fn api_key_binds_requests_strictly_to_its_organization(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let org_a = tenancy::ensure_initial_organization(&user).await?;

    let org_b = create!(Organization {
        name: "API Org B",
        slug: format!("api-org-b-{}", laravel::str::random(6).to_lowercase()),
        owner: &user,
    })
    .await?;
    create!(OrganizationMembership {
        organization: &org_b,
        user: &user,
        role: roles::OWNER,
    })
    .await?;

    let plain_token = format!("sk_{}", laravel::str::random(40));
    let token_hash = hex::encode(Sha256::digest(plain_token.as_bytes()));
    create!(ApiKey {
        organization: &org_b,
        user: &user,
        name: "Org B CI",
        token_hash: token_hash,
    })
    .await?;

    // Create a project in Org A directly to ensure Org B's key never sees it.
    create!(Project {
        user_id: user.id,
        organization_id: Some(org_a.id),
        name: "Org A Private",
        description: None,
        status: "active",
    })
    .await?;

    app.post("/api/v1/projects")
        .header("authorization", format!("Bearer {plain_token}"))
        .json(json!({ "name": "Org B Via Key" }))
        .await
        .assert_ok();

    let org_b_projects = Project::query()
        .filter(Project::organization_id.eq(org_b.id))
        .get()
        .await?;
    assert_eq!(org_b_projects.len(), 1);
    assert_eq!(org_b_projects[0].name, "Org B Via Key");

    app.get("/api/v1/projects")
        .header("authorization", format!("Bearer {plain_token}"))
        .await
        .assert_ok()
        .assert_json_count(1);

    Ok(())
}

#[laravel::test]
async fn demoted_viewer_cannot_delete_previously_authored_project(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let member = User::factory().create().await?;
    create!(OrganizationMembership {
        organization: &org,
        user: &member,
        role: roles::VIEWER,
    })
    .await?;

    let project = create!(Project {
        user_id: member.id,
        organization_id: Some(org.id),
        name: "Legacy Author Project",
        description: None,
        status: "active",
    })
    .await?;

    app.delete(format!("/projects/{}", project.id))
        .acting_as(&member)
        .with_session(json!({
            "mfa.verified": true,
            ACTIVE_ORGANIZATION_KEY: org.id,
        }))
        .await
        .assert_forbidden();

    assert!(Project::find(project.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn stripe_webhook_reprocesses_unprocessed_event_and_respects_plan_slug(app: Application) -> laravel::Result<()> {
    // SAFETY: fixed test secret matching tests/stripe.rs.
    unsafe { std::env::set_var("STRIPE_WEBHOOK_SECRET", SECRET) };

    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    let payload = json!({
        "id": "evt_retry_reprocess_1",
        "type": "customer.subscription.created",
        "data": { "object": {
            "id": "sub_retry_1",
            "status": "active",
            "customer": "cus_retry_1",
            "metadata": {
                "organization_id": org.id.to_string(),
                "plan_slug": "business"
            }
        }}
    })
    .to_string();
    let payload_hash = hex::encode(Sha256::digest(payload.as_bytes()));

    // Simulate an earlier crashed delivery: row exists with processed_at = NULL.
    create!(IncomingWebhookEvent {
        provider: "stripe",
        event_id: "evt_retry_reprocess_1",
        event_type: "customer.subscription.created",
        payload_hash: payload_hash,
    })
    .await?;

    app.post("/api/webhooks/stripe")
        .header("stripe-signature", sign_stripe(&payload))
        .header("content-type", "application/json")
        .body(payload.clone())
        .await
        .assert_ok()
        .assert_json(json!({ "received": true }));

    let subs = Subscription::query()
        .filter(Subscription::provider_subscription_id.eq("sub_retry_1"))
        .get()
        .await?;
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].plan_slug, "business");
    assert_eq!(subs[0].status, "active");

    let recorded = IncomingWebhookEvent::first_where(IncomingWebhookEvent::event_id.eq("evt_retry_reprocess_1"))
        .await?
        .expect("event row must exist");
    assert!(recorded.processed_at.is_some());

    // Subsequent delivery after processed_at is set is treated as a duplicate.
    app.post("/api/webhooks/stripe")
        .header("stripe-signature", sign_stripe(&payload))
        .header("content-type", "application/json")
        .body(payload)
        .await
        .assert_ok()
        .assert_json(json!({ "received": true, "duplicate": true }));

    Ok(())
}

#[laravel::test]
async fn ownership_transfer_is_atomic_and_consistent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let successor = User::factory().create().await?;
    create!(OrganizationMembership {
        organization: &org,
        user: &successor,
        role: roles::ADMIN,
    })
    .await?;

    app.post(format!("/api/v1/organizations/{}/transfer-ownership", org.id))
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .json(json!({ "user_id": successor.id }))
        .await
        .assert_ok();

    let updated_org = Organization::find(org.id).await?.expect("org should exist");
    assert_eq!(updated_org.owner_id, successor.id);

    let old_owner_membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(org.id) & OrganizationMembership::user_id.eq(owner.id),
    )
    .await?
    .expect("old owner membership");
    let new_owner_membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(org.id) & OrganizationMembership::user_id.eq(successor.id),
    )
    .await?
    .expect("new owner membership");

    assert_eq!(old_owner_membership.role, roles::ADMIN);
    assert_eq!(new_owner_membership.role, roles::OWNER);

    // Previous owner can no longer transfer ownership.
    app.post(format!("/api/v1/organizations/{}/transfer-ownership", org.id))
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .json(json!({ "user_id": owner.id }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn ai_config_preserves_byok_key_when_omitted_and_web_billing_enforces_rbac(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    // Set initial BYOK key.
    app.put("/api/v1/ai/config")
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .json(json!({
            "provider": "openai-compatible",
            "model": "gpt-4o",
            "api_key": "sk-byok-secret-123"
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "provider": "openai-compatible", "model": "gpt-4o", "key_configured": true }));

    // Update model without re-sending api_key -> existing encrypted key must be preserved.
    app.put("/api/v1/ai/config")
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .json(json!({
            "provider": "openai-compatible",
            "model": "gpt-4o-mini"
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "provider": "openai-compatible", "model": "gpt-4o-mini", "key_configured": true }));

    // Explicitly passing clear_api_key: true clears the stored key.
    app.put("/api/v1/ai/config")
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .json(json!({
            "provider": "fake",
            "model": null,
            "clear_api_key": true
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "provider": "fake", "model": null, "key_configured": false }));

    // Viewer cannot subscribe or cancel via web billing routes.
    let viewer = User::factory().create().await?;
    create!(OrganizationMembership {
        organization: &org,
        user: &viewer,
        role: roles::VIEWER,
    })
    .await?;

    app.post("/billing/subscribe")
        .acting_as(&viewer)
        .with_session(json!({
            "mfa.verified": true,
            ACTIVE_ORGANIZATION_KEY: org.id,
        }))
        .json(json!({ "plan_slug": "professional" }))
        .await
        .assert_forbidden();

    app.post("/billing/cancel")
        .acting_as(&viewer)
        .with_session(json!({
            "mfa.verified": true,
            ACTIVE_ORGANIZATION_KEY: org.id,
        }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn accepting_invitation_for_existing_member_returns_persisted_role(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let existing_member = User::factory().create().await?;

    create!(OrganizationMembership {
        organization: &org,
        user: &existing_member,
        role: roles::VIEWER,
    })
    .await?;

    let token = laravel::str::random(40);
    let token_hash = hex::encode(Sha256::digest(token.as_bytes()));
    let expires_at = (laravel::now() + laravel::time::ToSpan::days(7)).timestamp();
    create!(OrganizationInvitation {
        organization: &org,
        email: &existing_member.email,
        role: roles::ADMIN,
        token_hash: token_hash,
        expires_at: expires_at,
    })
    .await?;

    app.post(format!("/invitations/{token}/accept"))
        .acting_as(&existing_member)
        .with_session(json!({ "mfa.verified": true }))
        .await
        .assert_ok()
        .assert_json(json!({
            "organization_id": org.id,
            "role": roles::VIEWER,
        }));

    Ok(())
}

#[laravel::test]
async fn api_key_cannot_cross_organization_on_org_parameterized_routes_or_search(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let org_a = tenancy::ensure_initial_organization(&user).await?;

    let org_b = create!(Organization {
        name: "Secret Beta Org",
        slug: format!("secret-beta-{}", laravel::str::random(6).to_lowercase()),
        owner: &user,
    })
    .await?;
    create!(OrganizationMembership {
        organization: &org_b,
        user: &user,
        role: roles::OWNER,
    })
    .await?;

    let member_b = User::factory().create().await?;
    let membership_b = create!(OrganizationMembership {
        organization: &org_b,
        user: &member_b,
        role: roles::MEMBER,
    })
    .await?;

    // Issue a scoped API key strictly bound to Org A.
    let plain_token = format!("sk_{}", laravel::str::random(40));
    let token_hash = hex::encode(Sha256::digest(plain_token.as_bytes()));
    create!(ApiKey {
        organization: &org_a,
        user: &user,
        name: "Org A Scoped Key",
        token_hash: token_hash,
    })
    .await?;

    // Org A key MUST be rejected on every Org B parameterized route.
    app.post(format!("/api/v1/organizations/{}/invitations", org_b.id))
        .token(&plain_token)
        .json(json!({ "email": "intruder@example.test", "role": "member" }))
        .await
        .assert_forbidden();

    app.patch(format!(
        "/api/v1/organizations/{}/members/{}/role",
        org_b.id, membership_b.id
    ))
    .token(&plain_token)
    .json(json!({ "role": "admin" }))
    .await
    .assert_forbidden();

    app.delete(format!(
        "/api/v1/organizations/{}/members/{}",
        org_b.id, membership_b.id
    ))
    .token(&plain_token)
    .await
    .assert_forbidden();

    app.post(format!("/api/v1/organizations/{}/transfer-ownership", org_b.id))
        .token(&plain_token)
        .json(json!({ "user_id": member_b.id }))
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/organizations/{}/export", org_b.id))
        .token(&plain_token)
        .await
        .assert_forbidden();

    app.post(format!("/api/v1/organizations/{}/deletion", org_b.id))
        .token(&plain_token)
        .await
        .assert_forbidden();

    // API search with Org A key must NOT disclose Org B by name.
    let search_res = app.get("/api/v1/search?q=Secret").token(&plain_token).await;
    search_res.assert_ok();
    assert!(
        search_res.json()["organizations"].as_array().unwrap().is_empty(),
        "API key scoped to Org A must not leak Org B in search results"
    );

    Ok(())
}

#[laravel::test]
async fn viewer_rbac_enforced_on_sensitive_reads_export_and_before_metering(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    let viewer = User::factory().create().await?;
    create!(OrganizationMembership {
        organization: &org,
        user: &viewer,
        role: roles::VIEWER,
    })
    .await?;

    let viewer_token = format!("sk_{}", laravel::str::random(40));
    create!(ApiKey {
        organization: &org,
        user: &viewer,
        name: "Viewer Key",
        token_hash: hex::encode(Sha256::digest(viewer_token.as_bytes())),
    })
    .await?;

    // Viewer cannot list org API keys, webhooks, billing subscription, or export org data.
    app.get("/api/v1/api-keys")
        .token(&viewer_token)
        .await
        .assert_forbidden();
    app.get("/api/v1/webhooks")
        .token(&viewer_token)
        .await
        .assert_forbidden();
    app.get("/api/v1/billing/subscription")
        .token(&viewer_token)
        .await
        .assert_forbidden();
    app.post(format!("/api/v1/organizations/{}/export", org.id))
        .token(&viewer_token)
        .await
        .assert_forbidden();

    // Viewer attempting POST /api/v1/projects is rejected BEFORE burning monthly API metering quota.
    app.post("/api/v1/projects")
        .token(&viewer_token)
        .json(json!({ "name": "Unauthorized Project" }))
        .await
        .assert_forbidden();

    let period = app::actions::metering::current_period();
    let used = app::actions::metering::used_in_period(org.id, "api.requests.monthly", &period).await?;
    assert_eq!(used, 0, "unauthorized project create must not consume API quota");

    Ok(())
}

#[laravel::test]
async fn secret_issuing_api_endpoints_validate_expiry_and_set_no_store(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    // Invalid expires_in_days must be rejected with 422.
    app.post("/api/v1/api-keys")
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "name": "Bad Expiry", "expires_in_days": 0 }))
        .await
        .assert_unprocessable();

    app.post("/api/v1/api-keys")
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "name": "Huge Expiry", "expires_in_days": 9999 }))
        .await
        .assert_unprocessable();

    // Secret-issuing endpoints return Cache-Control: no-store.
    let key_res = app
        .post("/api/v1/api-keys")
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "name": "Good Key", "expires_in_days": 30 }))
        .await;
    key_res.assert_ok();
    assert!(
        key_res
            .header("cache-control")
            .is_some_and(|value| value.contains("no-store")),
        "API key creation must send Cache-Control: no-store"
    );

    let webhook_res = app
        .post("/api/v1/webhooks")
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "url": "https://8.8.8.8/hook" }))
        .await;
    webhook_res.assert_ok();
    assert!(
        webhook_res
            .header("cache-control")
            .is_some_and(|value| value.contains("no-store")),
        "Webhook creation must send Cache-Control: no-store"
    );

    let invite_res = app
        .post(format!("/api/v1/organizations/{}/invitations", org.id))
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "email": "new-member@example.test", "role": "member" }))
        .await;
    invite_res.assert_ok();
    assert!(
        invite_res
            .header("cache-control")
            .is_some_and(|value| value.contains("no-store")),
        "Invitation creation must send Cache-Control: no-store"
    );

    Ok(())
}

#[laravel::test]
async fn metering_rejects_non_positive_amount_and_handles_cold_idempotent_burst(
    _app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;

    assert!(
        app::actions::metering::consume(org.id, "api.requests.monthly", 0, "zero-amt")
            .await
            .is_err()
    );
    assert!(
        app::actions::metering::consume(org.id, "api.requests.monthly", -5, "neg-amt")
            .await
            .is_err()
    );

    let first = app::actions::metering::consume(org.id, "api.requests.monthly", 5, "cold-key-1").await?;
    let dup = app::actions::metering::consume(org.id, "api.requests.monthly", 5, "cold-key-1").await?;
    assert!(first);
    assert!(!dup);

    let period = app::actions::metering::current_period();
    let used = app::actions::metering::used_in_period(org.id, "api.requests.monthly", &period).await?;
    assert_eq!(used, 5);

    Ok(())
}

#[laravel::test]
async fn transferred_initial_organization_is_never_reclaimed_after_removal(app: Application) -> laravel::Result<()> {
    let original_owner = User::factory().create().await?;
    let initial_org = tenancy::ensure_initial_organization(&original_owner).await?;

    let new_owner = User::factory().create().await?;
    create!(OrganizationMembership {
        organization: &initial_org,
        user: &new_owner,
        role: roles::ADMIN,
    })
    .await?;

    // Transfer ownership of the initial `user-{id}` organization to `new_owner`.
    app.post(format!("/api/v1/organizations/{}/transfer-ownership", initial_org.id))
        .acting_as(&original_owner)
        .with_session(json!({ "mfa.verified": true }))
        .json(json!({ "user_id": new_owner.id }))
        .await
        .assert_ok();

    // Remove `original_owner` from the transferred organization.
    let former_membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(initial_org.id)
            & OrganizationMembership::user_id.eq(original_owner.id),
    )
    .await?
    .expect("former owner should still be an admin before removal");
    app.delete(format!(
        "/api/v1/organizations/{}/members/{}",
        initial_org.id, former_membership.id
    ))
    .acting_as(&new_owner)
    .with_session(json!({ "mfa.verified": true }))
    .await
    .assert_ok();

    // Next tenant-resolving call for `original_owner` MUST provision a brand-new
    // organization and NEVER re-grant membership in the transferred organization.
    let fresh_org = tenancy::ensure_initial_organization(&original_owner).await?;
    assert_ne!(
        fresh_org.id, initial_org.id,
        "former owner must get a distinct organization instead of reclaiming the transferred slug"
    );
    assert_eq!(fresh_org.owner_id, original_owner.id);

    let reclaimed = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(initial_org.id)
            & OrganizationMembership::user_id.eq(original_owner.id),
    )
    .await?;
    assert!(
        reclaimed.is_none(),
        "former owner must never regain membership in the transferred organization"
    );

    Ok(())
}

#[laravel::test]
async fn billing_page_separates_subscription_status_from_flash_status(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.get("/billing")
        .acting_as(&owner)
        .with_session(json!({ "mfa.verified": true }))
        .await
        .assert_inertia()
        .component("Billing/Index")
        .equals("subscription_status", "none")
        .equals("status", serde_json::Value::Null);

    Ok(())
}
