#![cfg(feature = "developer-platform")]

use app::actions::developer::registry;
use app::actions::tenancy;
use app::models::developer::*;
use app::models::{OrganizationMembership, User};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use serde_json::Value;

fn session(request: TestRequest, user: &User, org: i64) -> TestRequest {
    request
        .acting_as(user)
        .with_session(json!({"mfa.verified":true, "active_organization_id":org}))
}

fn id(response: &TestResponse) -> i64 {
    response.assert_ok().json()["id"].as_i64().expect("resource ID")
}

fn terms(version: i64) -> Value {
    json!({
        "version": version, "api_version":"v1", "price_minor":0, "currency":"USD",
        "description":"Synthetic release", "scopes":"installation.read actions.invoke"
    })
}

async fn client(app_id: i64, environment: &str) -> laravel::Result<AppClient> {
    create!(AppClient {
        app_id,
        environment,
        client_id: format!("sample-{environment}-{app_id}"),
        secret_hash: "synthetic-unusable-digest",
        redirect_uri: "http://127.0.0.1:11011/callback",
        generation: 1_i64,
    })
    .await
}

async fn release(app_id: i64, version: i64, status: &str) -> laravel::Result<AppRelease> {
    create!(AppRelease {
        app_id,
        version,
        status,
        api_version: "v1",
        scopes: "actions.invoke installation.read",
        description: "Synthetic",
        price_minor: 0_i64,
        currency: "USD",
    })
    .await
}

async fn consent(
    org: i64,
    actor: i64,
    client: &AppClient,
    release: &AppRelease,
    branch: i64,
    scopes: &str,
) -> laravel::Result<AppInstallation> {
    db::transaction(async |_| registry::install(org, actor, client, release, branch, scopes).await).await
}

#[laravel::test]
async fn developer_navigation_tracks_the_verified_manager_guard(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.get("/dashboard")
        .acting_as(&owner)
        .with_session(json!({"mfa.verified": true}))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("developer_platform", true);
    let org = tenancy::ensure_initial_organization(&owner).await?.id;
    let unverified = User::factory().unverified().create().await?;
    let other = tenancy::ensure_initial_organization(&unverified).await?.id;
    create!(OrganizationMembership {
        organization_id: other,
        user_id: owner.id,
        role: "viewer"
    })
    .await?;

    session(app.get("/profile"), &owner, org)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("developer_platform", true);
    session(app.get("/developer"), &owner, org).await.assert_ok();

    let outsider = User::factory().create().await?;
    tenancy::ensure_initial_organization(&outsider).await?;
    for (user, tenant) in [(&unverified, other), (&owner, other), (&outsider, org)] {
        for path in ["/dashboard", "/profile"] {
            session(app.get(path), user, tenant)
                .await
                .assert_ok()
                .assert_inertia()
                .equals("developer_platform", false);
        }
        session(app.get("/developer"), user, tenant).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn developer_enrollment_is_tenant_bound_and_release_terms_are_immutable(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?.id;
    let registration = json!({"name":"Sample", "kind":"agent", "visibility":"private"});
    session(app.post("/developer/apps"), &owner, org)
        .json(registration.clone())
        .await
        .assert_forbidden();

    let account = session(app.post("/developer/accounts"), &owner, org)
        .json(json!({}))
        .await;
    let account_id = id(&account);
    session(app.post("/developer/accounts"), &owner, org)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("id", account_id);
    app.assert_database_count("developer_accounts", 1).await;

    let application = session(app.post("/developer/apps"), &owner, org)
        .json(registration)
        .await;
    let app_id = id(&application);
    application
        .assert_json_path("developer_org_id", org)
        .assert_json_path("kind", "agent");
    let releases = format!("/developer/apps/{app_id}/releases");
    for (field, value) in [
        ("price_minor", json!(50)),
        ("price_minor", json!(-1)),
        ("currency", json!("usd")),
        ("version", json!(0)),
        ("version", json!(9_007_199_254_740_992_i64)),
        ("scopes", json!("unregistered")),
        ("api_version", json!("v42")),
    ] {
        let mut invalid = terms(1);
        invalid[field] = value;
        session(app.post(&releases), &owner, org)
            .json(invalid)
            .await
            .assert_unprocessable();
    }
    let draft = session(app.post(&releases), &owner, org).json(terms(1)).await;
    let release_id = id(&draft);
    draft
        .assert_json_path("status", "draft")
        .assert_json_path("scopes", "actions.invoke installation.read");
    session(app.post(&releases), &owner, org)
        .json(terms(1))
        .await
        .assert_status(409);

    let publisher = format!("{releases}/{release_id}/publish");
    let other = User::factory().create().await?;
    let other_org = tenancy::ensure_initial_organization(&other).await?.id;
    session(app.post("/developer/accounts"), &other, other_org)
        .json(json!({}))
        .await
        .assert_ok();
    session(app.get("/developer/apps"), &other, other_org)
        .await
        .assert_ok()
        .assert_json_count(0);
    session(app.get(&releases), &other, other_org).await.assert_not_found();
    session(app.post(&publisher), &other, other_org)
        .json(json!({}))
        .await
        .assert_not_found();
    session(app.post(&publisher), &owner, org)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("status", "released");
    session(app.post(&publisher), &owner, org)
        .json(json!({}))
        .await
        .assert_status(409);

    let platform_admin = User::factory().platform_admin().create().await?;
    create!(OrganizationMembership {
        organization_id: org,
        user_id: platform_admin.id,
        role: "viewer"
    })
    .await?;
    session(app.post("/developer/accounts"), &platform_admin, org)
        .json(json!({}))
        .await
        .assert_forbidden();
    session(app.post("/developer/branches"), &platform_admin, org)
        .json(json!({"name":"Main"}))
        .await
        .assert_forbidden();
    app.assert_database_has(
        "audit_logs",
        json!({"action":"developer.release_published","organization_id":org,"resource_id":release_id}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn sandbox_provisions_a_real_tenant_and_explicit_branches(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?.id;
    session(app.post("/developer/accounts"), &owner, org)
        .json(json!({}))
        .await
        .assert_ok();
    let sandbox = session(app.post("/developer/sandboxes"), &owner, org)
        .json(json!({"name":"Test tenant"}))
        .await;
    sandbox.assert_ok().assert_json_path("developer_org_id", org);
    let sandbox_org = sandbox.json()["organization_id"].as_i64().unwrap();
    assert_ne!(org, sandbox_org);
    app.assert_database_has(
        "organization_memberships",
        json!({"organization_id":sandbox_org,"user_id":owner.id,"role":"owner"}),
    )
    .await;
    session(app.get("/developer/branches"), &owner, sandbox_org)
        .await
        .assert_ok()
        .assert_json_count(0);
    let mut ids = Vec::new();
    for name in ["Main", "Secondary"] {
        ids.push(id(&session(app.post("/developer/branches"), &owner, sandbox_org)
            .json(json!({"name":name}))
            .await));
    }
    session(app.post("/developer/branches"), &owner, sandbox_org)
        .json(json!({"name":"Main"}))
        .await
        .assert_status(409);
    session(
        app.get(format!("/developer/branches?before={}", ids[1])),
        &owner,
        sandbox_org,
    )
    .await
    .assert_ok()
    .assert_json_count(1)
    .assert_json_path("0.id", ids[0]);
    session(app.get("/developer/branches"), &owner, org)
        .await
        .assert_ok()
        .assert_json_count(0);
    session(app.get("/developer/sandboxes"), &owner, org)
        .await
        .assert_ok()
        .assert_json_path("0.organization_id", sandbox_org);

    let application = create!(DeveloperApp {
        developer_org_id: org,
        name: "Sandbox app",
        kind: "service",
        visibility: "private",
        status: "active"
    })
    .await?;
    let dev = client(application.id, "development").await?;
    let prod = client(application.id, "production").await?;
    let draft = release(application.id, 1, "draft").await?;
    let published = release(application.id, 2, "released").await?;
    let real_branch = create!(AppBranch {
        organization_id: org,
        name: "Main"
    })
    .await?;
    registry::eligible(sandbox_org, &dev, &draft, ids[0]).await?;
    let installed = consent(sandbox_org, owner.id, &dev, &draft, ids[0], "installation.read").await?;
    assert_eq!((installed.branch_id, installed.organization_id), (ids[0], sandbox_org));
    for (tenant, client, version, branch) in [
        (org, &dev, &draft, real_branch.id),
        (sandbox_org, &prod, &published, ids[0]),
        (org, &prod, &draft, real_branch.id),
        (org, &prod, &published, ids[0]),
    ] {
        assert_eq!(
            registry::eligible(tenant, client, version, branch)
                .await
                .unwrap_err()
                .status()
                .as_u16(),
            404
        );
    }
    let private_install = consent(org, owner.id, &prod, &published, real_branch.id, "installation.read").await?;
    assert_eq!(
        (private_install.organization_id, private_install.app_id),
        (org, application.id)
    );
    let outsider = User::factory().create().await?;
    let unrelated_org = tenancy::ensure_initial_organization(&outsider).await?.id;
    let unrelated_branch = create!(AppBranch {
        organization_id: unrelated_org,
        name: "Main"
    })
    .await?;
    assert_eq!(
        registry::eligible(unrelated_org, &prod, &published, unrelated_branch.id)
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        404
    );
    session(app.post("/developer/accounts"), &outsider, unrelated_org)
        .json(json!({}))
        .await
        .assert_ok();
    let other_sandbox = session(app.post("/developer/sandboxes"), &outsider, unrelated_org)
        .json(json!({"name":"Other sandbox"}))
        .await;
    let other_sandbox_id = other_sandbox.assert_ok().json()["organization_id"].as_i64().unwrap();
    let sandbox_branch = create!(AppBranch {
        organization_id: other_sandbox_id,
        name: "Main"
    })
    .await?;
    assert_eq!(
        registry::eligible(other_sandbox_id, &dev, &draft, sandbox_branch.id)
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        404
    );
    Ok(())
}

#[laravel::test]
async fn releasing_updates_waits_for_explicit_consent_and_old_permissions_do_not_carry_over(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let developer = tenancy::ensure_initial_organization(&author).await?.id;
    let manager = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&manager).await?.id;
    let branch = create!(AppBranch {
        organization_id: org,
        name: "Main"
    })
    .await?;
    let other_branch = create!(AppBranch {
        organization_id: org,
        name: "Other"
    })
    .await?;
    let application = create!(DeveloperApp {
        developer_org_id: developer,
        name: "Public",
        kind: "service",
        visibility: "public",
        status: "active"
    })
    .await?;
    let prod = client(application.id, "production").await?;
    let old = release(application.id, 1, "released").await?;
    let first = consent(org, manager.id, &prod, &old, branch.id, "actions.invoke").await?;
    assert_eq!(first.generation, 1);
    let independent = consent(org, manager.id, &prod, &old, other_branch.id, "actions.invoke").await?;

    session(app.post("/developer/accounts"), &author, developer)
        .json(json!({}))
        .await
        .assert_ok();
    let mut new_terms = terms(2);
    new_terms["scopes"] = json!("installation.read events.manage");
    new_terms["price_minor"] = json!(499);
    let created = session(
        app.post(format!("/developer/apps/{}/releases", application.id)),
        &author,
        developer,
    )
    .json(new_terms)
    .await;
    let mut new = AppRelease::find_or_fail(id(&created)).await?;
    let publish = format!("/developer/apps/{}/releases/{}/publish", application.id, new.id);
    session(app.post(&publish), &author, developer)
        .json(json!({}))
        .await
        .assert_status(409);
    // Marketplace owns the independent review. Its approved row is the registry's input.
    update!(new { status: "approved" }).await?;
    session(app.post(&publish), &author, developer)
        .json(json!({}))
        .await
        .assert_ok();
    let offered = AppRelease::find_or_fail(new.id).await?;
    let still_old = AppInstallation::find_or_fail(first.id).await?;
    assert_eq!((still_old.release_id, still_old.generation), (old.id, 1));
    assert_eq!(
        consent(org, manager.id, &prod, &offered, branch.id, "actions.invoke")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        422
    );
    let upgraded = consent(org, manager.id, &prod, &offered, branch.id, "events.manage").await?;
    assert_eq!(upgraded.id, first.id);
    assert_eq!(
        (upgraded.release_id, upgraded.generation, upgraded.scopes.as_str()),
        (new.id, 2, "events.manage")
    );
    assert_eq!(
        consent(org, manager.id, &prod, &old, branch.id, "actions.invoke")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        409
    );

    let observed_generation = registry::consent_generation(org, &prod, &offered, branch.id).await?;
    assert_eq!(observed_generation, 2);
    let uninstall = format!("/developer/installations/{}", upgraded.id);
    session(app.delete(&uninstall), &author, developer)
        .await
        .assert_not_found();
    session(app.get("/developer/installations"), &author, developer)
        .await
        .assert_ok()
        .assert_json_count(0);
    for _ in 0..2 {
        session(app.delete(&uninstall), &manager, org)
            .await
            .assert_ok()
            .assert_json_path("generation", 3)
            .assert_json_path("status", "uninstalled")
            .assert_json_path("scopes", "");
    }
    // A second consent screen opened before uninstall must not revive the grant.
    let stale_decision = db::transaction(async |_| {
        let installation = registry::install(org, manager.id, &prod, &offered, branch.id, "installation.read").await?;
        if Some(installation.generation) != observed_generation.checked_add(1) {
            laravel::abort!(409, "Consent screen is out of date.");
        }
        Ok(installation)
    })
    .await;
    assert_eq!(stale_decision.unwrap_err().status().as_u16(), 409);
    let still_removed = AppInstallation::find_or_fail(upgraded.id).await?;
    assert_eq!(
        (still_removed.status.as_str(), still_removed.generation),
        ("uninstalled", 3)
    );
    assert_eq!(
        consent(org, manager.id, &prod, &old, branch.id, "actions.invoke")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        409
    );
    let again = consent(org, manager.id, &prod, &offered, branch.id, "installation.read").await?;
    assert_eq!(
        (again.id, again.generation, again.approved_by),
        (first.id, 4, manager.id)
    );
    let untouched = AppInstallation::find_or_fail(independent.id).await?;
    assert_eq!((untouched.generation, untouched.release_id), (1, old.id));
    Ok(())
}

#[laravel::test]
async fn grant_decision_rechecks_current_client_release_actor_and_app(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&user).await?.id;
    let branch = create!(AppBranch {
        organization_id: org,
        name: "Main"
    })
    .await?;
    let mut application = create!(DeveloperApp {
        developer_org_id: org,
        name: "Private",
        kind: "service",
        visibility: "private",
        status: "active"
    })
    .await?;
    let mut prod = client(application.id, "production").await?;
    let version = release(application.id, 1, "released").await?;
    let stale = prod.clone();
    update!(prod { generation: 2_i64 }).await?;
    assert_eq!(
        consent(org, user.id, &stale, &version, branch.id, "installation.read")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        409
    );

    let other_app = create!(DeveloperApp {
        developer_org_id: org,
        name: "Other",
        kind: "agent",
        visibility: "private",
        status: "active"
    })
    .await?;
    let other_version = release(other_app.id, 1, "released").await?;
    assert_eq!(
        consent(org, user.id, &prod, &other_version, branch.id, "installation.read")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        404
    );
    let viewer = User::factory().platform_admin().create().await?;
    create!(OrganizationMembership {
        organization_id: org,
        user_id: viewer.id,
        role: "viewer"
    })
    .await?;
    assert_eq!(
        consent(org, viewer.id, &prod, &version, branch.id, "installation.read")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        403
    );
    let mut wrong_price = version.clone();
    wrong_price.price_minor = 100;
    assert_eq!(
        consent(org, user.id, &prod, &wrong_price, branch.id, "installation.read")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        409
    );
    update!(application { status: "suspended" }).await?;
    assert_eq!(
        consent(org, user.id, &prod, &version, branch.id, "installation.read")
            .await
            .unwrap_err()
            .status()
            .as_u16(),
        404
    );
    app.assert_database_empty("app_installations").await;
    Ok(())
}
