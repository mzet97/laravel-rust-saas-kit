#![cfg(feature = "developer-platform")]

use app::actions::{developer::market::entitled, tenancy};
use app::models::app_market::AppMarketEntitlement;
use app::models::developer::*;
use app::models::{AuditLog, OrganizationMembership, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn release(app_id: i64, version: i64, status: &str) -> laravel::Result<AppRelease> {
    create!(AppRelease {
        app_id,
        version,
        api_version: "v1",
        scopes: "installation.read",
        status,
        description: "Synthetic local release",
        price_minor: 1001_i64,
        currency: "USD",
    })
    .await
}

async fn client(app_id: i64, environment: &str) -> laravel::Result<AppClient> {
    create!(AppClient {
        app_id,
        environment,
        client_id: format!("local-{app_id}-{environment}"),
        secret_hash: "fixture-digest",
        redirect_uri: "https://apps.example.org/callback?private=never-disclose",
        generation: 1_i64,
    })
    .await
}

use std::sync::{
    Once,
    atomic::{AtomicBool, Ordering},
};

static PAID: AtomicBool = AtomicBool::new(false);

fn market_app() -> Application {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let mut host = app::support::developer::Capabilities::kit();
        host.require_settlement(|approval| {
            Box::pin(async move {
                Ok(PAID.load(Ordering::SeqCst)
                    && approval.generation == 1
                    && approval.price_minor == 1001
                    && approval.currency == "USD"
                    && approval.platform_minor == 100
                    && approval.developer_minor == 901)
            })
        });
        host.install();
    });
    app::testing::configure().create()
}

#[laravel::test(app = market_app)]
async fn independent_review_precedes_publication_and_discovery(app: Application) -> laravel::Result<()> {
    let publisher = User::factory().platform_admin().create().await?;
    let reviewer = User::factory().platform_admin().create().await?;
    let outsider = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&publisher).await?;
    create!(DeveloperAccount {
        user_id: publisher.id,
        organization_id: org.id
    })
    .await?;
    let listing = create!(DeveloperApp {
        developer_org_id: org.id,
        name: "Local utility",
        visibility: "public",
        kind: "service",
        status: "active"
    })
    .await?;
    let prod = client(listing.id, "production").await?;
    let draft = release(listing.id, 1, "draft").await?;
    let session = json!({"active_organization_id":org.id, "mfa.verified":true});
    let verified = json!({"mfa.verified":true});
    let submit = format!("/developer/releases/{}/submission", draft.id);
    let review = format!("/developer/releases/{}/review", draft.id);
    app.post(&submit)
        .acting_as(&publisher)
        .with_session(session.clone())
        .await
        .assert_ok();
    app.post(&submit)
        .acting_as(&publisher)
        .with_session(session.clone())
        .await
        .assert_status(409);
    let publish = format!("/developer/apps/{}/releases/{}/publish", listing.id, draft.id);
    app.post(&publish)
        .acting_as(&publisher)
        .with_session(session.clone())
        .await
        .assert_status(409);
    app.post(&review)
        .acting_as(&publisher)
        .with_session(session.clone())
        .json(json!({"decision":"approve"}))
        .await
        .assert_not_found();
    app.get("/developer/reviews")
        .acting_as(&publisher)
        .with_session(session.clone())
        .await
        .assert_ok()
        .assert_json(json!({"reviews":[]}));
    app.post(&review)
        .acting_as(&outsider)
        .with_session(verified.clone())
        .json(json!({"decision":"approve"}))
        .await
        .assert_not_found();
    let pending = app
        .get("/developer/reviews")
        .acting_as(&reviewer)
        .with_session(verified.clone())
        .await;
    pending.assert_ok();
    assert_eq!(pending.json()["reviews"][0]["release_id"], draft.id);
    app.post(&review)
        .acting_as(&reviewer)
        .with_session(verified.clone())
        .json(json!({"decision":"approve"}))
        .await
        .assert_ok()
        .assert_json(json!({"status":"approved"}));
    app.get("/developer/marketplace")
        .acting_as(&outsider)
        .with_session(verified.clone())
        .await
        .assert_ok()
        .assert_json(json!({"apps":[]}));
    app.post(&publish)
        .acting_as(&publisher)
        .with_session(session.clone())
        .await
        .assert_ok()
        .assert_json(json!({"status":"released"}));
    let second = release(listing.id, 2, "draft").await?;
    app.post(format!("/developer/releases/{}/submission", second.id))
        .acting_as(&publisher)
        .with_session(session)
        .await
        .assert_ok();
    app.post(format!("/developer/releases/{}/review", second.id))
        .acting_as(&reviewer)
        .with_session(verified.clone())
        .json(json!({"decision":"reject"}))
        .await
        .assert_ok();
    for (query, expected) in [("UTILITY", 1), ("synthetic", 1), ("missing", 0), ("%25", 0), ("_", 0)] {
        let found = app
            .get(format!("/developer/marketplace?q={query}"))
            .acting_as(&outsider)
            .with_session(verified.clone())
            .await;
        found.assert_ok();
        assert_eq!(found.json()["apps"].as_array().unwrap().len(), expected);
    }
    let catalog = app
        .get("/developer/marketplace")
        .acting_as(&outsider)
        .with_session(verified)
        .await;
    catalog.assert_ok();
    let body = catalog.json();
    assert_eq!(body["apps"].as_array().unwrap().len(), 1);
    assert_eq!(body["apps"][0]["release_id"], draft.id);
    assert_eq!(body["apps"][0]["client_id"], prod.client_id);
    assert!(body["apps"][0].get("secret_hash").is_none());
    assert_eq!(body["apps"][0]["install_url"], "https://apps.example.org/install");
    assert!(!body.to_string().contains("never-disclose"));
    assert_eq!(AppRelease::find_or_fail(second.id).await?.status, "rejected");
    Ok(())
}

#[laravel::test(app = market_app)]
async fn paid_approval_binds_quote_tenant_release_and_generation(app: Application) -> laravel::Result<()> {
    let publisher = User::factory().create().await?;
    let owner = User::factory().create().await?;
    let viewer = User::factory().create().await?;
    let bookkeeper = User::factory().create().await?;
    let admin = User::factory().platform_admin().create().await?;
    let publisher_org = tenancy::ensure_initial_organization(&publisher).await?;
    let merchant = tenancy::ensure_initial_organization(&owner).await?;
    create!(OrganizationMembership {
        user: &bookkeeper,
        organization: &merchant,
        role: "billing"
    })
    .await?;
    create!(OrganizationMembership {
        user: &viewer,
        organization: &merchant,
        role: "viewer"
    })
    .await?;
    let listing = create!(DeveloperApp {
        developer_org_id: publisher_org.id,
        name: "Meter",
        visibility: "public",
        kind: "service",
        status: "active",
    })
    .await?;
    let prod = client(listing.id, "production").await?;
    let dev = client(listing.id, "development").await?;
    let paid = release(listing.id, 1, "released").await?;
    let branch = create!(AppBranch {
        organization_id: merchant.id,
        name: "main"
    })
    .await?;
    let mut install = create!(AppInstallation {
        app_id: listing.id,
        app_client_id: prod.id,
        release_id: paid.id,
        organization_id: merchant.id,
        branch_id: branch.id,
        approved_by: owner.id,
        scopes: "installation.read",
        status: "active",
        generation: 1_i64,
    })
    .await?;
    assert!(!entitled(&install, &paid).await?);
    let mut development = install.clone();
    development.app_client_id = dev.id;
    assert!(entitled(&development, &paid).await?);
    let mut free = paid.clone();
    free.price_minor = 0;
    assert!(entitled(&install, &free).await?);
    let approval = format!("/developer/installations/{}/billing-approval", install.id);
    let session = json!({"active_organization_id":merchant.id,"mfa.verified":true});
    let terms = json!({"release_id":paid.id,"generation":1,"price_minor":1001,"currency":"USD"});
    app.post(&approval)
        .acting_as(&viewer)
        .with_session(session.clone())
        .json(terms.clone())
        .await
        .assert_forbidden();
    app.post(&approval)
        .acting_as(&publisher)
        .with_session(json!({"active_organization_id":publisher_org.id,"mfa.verified":true}))
        .json(terms.clone())
        .await
        .assert_not_found();
    let mut changed = terms.clone();
    changed["currency"] = json!("EUR");
    app.post(&approval)
        .acting_as(&owner)
        .with_session(session.clone())
        .json(changed)
        .await
        .assert_status(409);
    let mut approval_ids = Vec::new();
    for approver in [&bookkeeper, &owner] {
        let response = app
            .post(&approval)
            .acting_as(approver)
            .with_session(session.clone())
            .json(terms.clone())
            .await;
        response.assert_ok().assert_json(json!({
            "release_id":paid.id,"generation":1,"price_minor":1001,"currency":"USD","developer_minor":901,"platform_minor":100
        }));
        approval_ids.push(response.json()["entitlement_id"].as_i64().unwrap());
    }
    assert_eq!(approval_ids[0], approval_ids[1]);
    // Approval alone cannot authorize production access with a settlement policy.
    assert!(!entitled(&install, &paid).await?);
    PAID.store(true, Ordering::SeqCst);
    assert!(entitled(&install, &paid).await?);
    PAID.store(false, Ordering::SeqCst);
    assert!(!entitled(&install, &paid).await?);
    PAID.store(true, Ordering::SeqCst);
    assert_eq!(
        AppMarketEntitlement::query()
            .filter(AppMarketEntitlement::installation_id.eq(install.id))
            .count()
            .await?,
        1
    );
    assert_eq!(
        AuditLog::query()
            .filter(AuditLog::action.eq("app_billing.approved") & AuditLog::organization_id.eq(merchant.id))
            .count()
            .await?,
        1
    );
    update!(install { generation: 2_i64 }).await?;
    assert!(!entitled(&install, &paid).await?);
    app.post(&approval)
        .acting_as(&owner)
        .with_session(session.clone())
        .json(terms)
        .await
        .assert_status(409);
    let suspend = format!("/developer/apps/{}/suspension", listing.id);
    app.post(&suspend)
        .acting_as(&owner)
        .with_session(session)
        .json(json!({"status":"suspended"}))
        .await
        .assert_not_found();
    for status in ["suspended", "suspended", "active"] {
        app.post(&suspend)
            .acting_as(&admin)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({"status":status}))
            .await
            .assert_ok();
    }
    for id in [prod.id, dev.id] {
        let revoked = AppClient::find_or_fail(id).await?;
        assert!(revoked.secret_hash.is_empty());
        assert_eq!(revoked.generation, 2);
    }
    let revoked = AppInstallation::find_or_fail(install.id).await?;
    assert_eq!(revoked.status, "uninstalled");
    assert_eq!(revoked.generation, 3);
    assert!(!entitled(&revoked, &paid).await?);
    Ok(())
}
