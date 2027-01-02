#![cfg(feature = "developer-platform")]

use app::actions::tenancy;
use app::models::developer::{AppNote, AppRequestCounter};
use app::models::{OrganizationMembership, User};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use laravel::http::client::reqwest::Url;
use laravel::model::update;
use laravel::testing::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const CALLBACK: &str = "https://publisher.example/callback";
const BASIC: &str = "installation.read";
const FULL: &str = "actions.invoke events.manage events.read extensions.read extensions.write installation.read";

struct Fixture {
    user: User,
    org: i64,
    app_id: i64,
    client: Value,
    branch: i64,
}

impl Fixture {
    fn session(&self) -> Value {
        json!({"mfa.verified":true,"active_organization_id":self.org})
    }

    async fn post(&self, app: &Application, path: &str, payload: Value) -> Value {
        let response = app
            .post(path)
            .acting_as(&self.user)
            .with_session(self.session())
            .json(payload)
            .await;
        response.assert_ok();
        response.json()
    }

    async fn register(app: &Application) -> laravel::Result<Self> {
        Self::register_with_visibility(app, "private").await
    }

    async fn register_with_visibility(app: &Application, visibility: &str) -> laravel::Result<Self> {
        let user = User::factory().create().await?;
        let org = tenancy::ensure_initial_organization(&user).await?.id;
        let mut f = Self {
            user,
            org,
            app_id: 0,
            client: Value::Null,
            branch: 0,
        };
        f.post(app, "/developer/accounts", json!({})).await;
        let listing = f
            .post(
                app,
                "/developer/apps",
                json!({"name":"Local assistant","visibility":visibility,"kind":"agent"}),
            )
            .await;
        f.app_id = listing["id"].as_i64().unwrap();
        f.branch = f.post(app, "/developer/branches", json!({"name":"Main"})).await["id"]
            .as_i64()
            .unwrap();
        let response = app
            .post("/developer/clients")
            .acting_as(&f.user)
            .with_session(f.session())
            .json(json!({"app_id":f.app_id,"environment":"production","redirect_uri":CALLBACK}))
            .await;
        response.assert_status(201);
        f.client = response.json();
        Ok(f)
    }

    async fn release(&self, app: &Application, version: i64, scopes: &str) -> i64 {
        let path = format!("/developer/apps/{}/releases", self.app_id);
        let release = self
            .post(
                app,
                &path,
                json!({"version":version,"api_version":format!("v{version}"),"scopes":scopes,
            "description":"Local test release","currency":"USD","price_minor":0}),
            )
            .await;
        let id = release["id"].as_i64().unwrap();
        self.post(app, &format!("{path}/{id}/publish"), json!({})).await;
        id
    }

    async fn consent(&self, app: &Application, release: i64, scope: &str, branch: i64, decision: &str) -> Value {
        let verifier = laravel::str::random(64);
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let mut url = Url::parse("http://localhost/developer/authorize").unwrap();
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", self.client["client_id"].as_str().unwrap())
            .append_pair("redirect_uri", CALLBACK)
            .append_pair("release_id", &release.to_string())
            .append_pair("branch_id", &branch.to_string())
            .append_pair("scope", scope)
            .append_pair("state", "opaque-test-state")
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
        let preview = app
            .get(format!("/developer/authorize?{}", url.query().unwrap()))
            .acting_as(&self.user)
            .with_session(self.session())
            .await;
        let page = preview.assert_ok().assert_inertia();
        page.component("Developer/Consent")
            .equals("branch_id", branch)
            .equals("organization_id", self.org);
        let consent = app
            .post("/developer/authorize")
            .acting_as(&self.user)
            .with_cookies_from(&preview)
            .form([
                ("consent_id", page.prop("consent_id").unwrap().as_str().unwrap()),
                ("decision", decision),
            ])
            .await;
        consent.assert_redirect();
        let callback = Url::parse(consent.header("location").unwrap()).unwrap();
        assert_eq!(callback.host_str(), Some("publisher.example"));
        let get = |name: &str| {
            callback
                .query_pairs()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.into_owned())
                .unwrap()
        };
        assert_eq!(get("state"), "opaque-test-state");
        if decision == "deny" {
            assert_eq!(get("error"), "access_denied");
            return Value::Null;
        }
        let exchange = app
            .post("/api/platform/oauth/token")
            .json(json!({
                "grant_type":"authorization_code","code":get("code"),"client_id":self.client["client_id"],
                "client_secret":self.client["client_secret"],"redirect_uri":CALLBACK,"code_verifier":verifier
            }))
            .await;
        exchange.assert_ok();
        exchange.json()
    }
}

fn base(grant: &Value) -> String {
    format!(
        "/api/platform/{}/organizations/{}/branches/{}/installations/{}",
        grant["api_version"].as_str().unwrap(),
        grant["organization_id"],
        grant["branch_id"],
        grant["installation_id"]
    )
}
fn bearer(grant: &Value) -> &str {
    grant["access_token"].as_str().unwrap()
}

#[laravel::test]
async fn version_upgrade_requires_consent_and_credentials_are_installation_specific(
    app: Application,
) -> laravel::Result<()> {
    let f = Fixture::register(&app).await?;
    let first = f.release(&app, 1, BASIC).await;
    let second_branch = f.post(&app, "/developer/branches", json!({"name":"East"})).await["id"]
        .as_i64()
        .unwrap();
    let old = f.consent(&app, first, BASIC, f.branch, "approve").await;
    let sibling = f.consent(&app, first, BASIC, second_branch, "approve").await;
    let path = base(&old);
    let response = app.get(&path).token(bearer(&old)).await;
    response.assert_ok();
    assert!(response.json().get("app").is_none());
    for invalid in [
        path.replace("/v1/", "/v2/"),
        path.replace("/v1/", "/v99/"),
        path.replace(&format!("/organizations/{}/", f.org), "/organizations/999999/"),
        path.replace(
            &format!("/branches/{}/", f.branch),
            &format!("/branches/{second_branch}/"),
        ),
        path.replace(
            &format!("/installations/{}", old["installation_id"]),
            &format!("/installations/{}", sibling["installation_id"]),
        ),
        base(&sibling),
    ] {
        app.get(invalid).token(bearer(&old)).await.assert_not_found();
    }
    let next = f.release(&app, 2, FULL).await;
    f.consent(&app, next, FULL, f.branch, "deny").await;
    app.get(&path).token(bearer(&old)).await.assert_ok();
    app.get(format!("{path}/actions"))
        .token(bearer(&old))
        .await
        .assert_forbidden();
    let upgraded = f.consent(&app, next, FULL, f.branch, "approve").await;
    assert_eq!(upgraded["installation_id"], old["installation_id"]);
    app.get(&path).token(bearer(&old)).await.assert_unauthorized();
    app.get(base(&upgraded))
        .token(bearer(&upgraded))
        .await
        .assert_ok()
        .assert_json(json!({"app":{"kind":"agent"}}));
    app.get(&path).token(bearer(&upgraded)).await.assert_not_found();
    app.delete(format!("/developer/installations/{}", upgraded["installation_id"]))
        .acting_as(&f.user)
        .with_session(f.session())
        .await
        .assert_ok();
    app.get(base(&upgraded))
        .token(bearer(&upgraded))
        .await
        .assert_unauthorized();
    app.get(base(&sibling)).token(bearer(&sibling)).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn proposals_require_explicit_current_approval_and_execute_at_most_once(app: Application) -> laravel::Result<()> {
    let f = Fixture::register(&app).await?;
    let release = f.release(&app, 1, FULL).await;
    let grant = f.consent(&app, release, FULL, f.branch, "approve").await;
    let path = format!("{}/actions", base(&grant));
    let request = json!({"action":"installation.note","input":{"text":"first note"},"idempotency_key":"request-01"});
    let sent = app.post(&path).token(bearer(&grant)).json(request.clone()).await;
    sent.assert_ok().assert_json(json!({"status":"pending"}));
    let id = sent.json()["id"].as_i64().unwrap();
    assert_eq!(AppNote::query().count().await?, 0);
    app.post(&path)
        .token(bearer(&grant))
        .json(request.clone())
        .await
        .assert_ok()
        .assert_json(json!({"id":id}));
    let mut conflict = request.clone();
    conflict["input"]["text"] = json!("other");
    app.post(&path)
        .token(bearer(&grant))
        .json(conflict)
        .await
        .assert_status(409);
    let approval = format!("/developer/actions/{id}/decision");
    let other = User::factory().create().await?;
    tenancy::ensure_initial_organization(&other).await?;
    app.post(&approval)
        .acting_as(&other)
        .with_session(json!({"mfa.verified":true}))
        .json(json!({"decision":"approve"}))
        .await
        .assert_not_found();
    f.post(&app, &approval, json!({"decision":"approve"})).await;
    app.post(&approval)
        .acting_as(&f.user)
        .with_session(f.session())
        .json(json!({"decision":"approve"}))
        .await
        .assert_status(409);
    app.get(format!("{path}/{id}"))
        .token(bearer(&grant))
        .await
        .assert_ok()
        .assert_json(json!({"status":"completed"}));
    assert_eq!(AppNote::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn stale_or_denied_agent_requests_never_execute(app: Application) -> laravel::Result<()> {
    let f = Fixture::register(&app).await?;
    let release = f.release(&app, 1, FULL).await;
    let grant = f.consent(&app, release, FULL, f.branch, "approve").await;
    let resource = base(&grant);
    let mut ids = Vec::new();
    for key in ["deny", "stale"] {
        let proposal = app
            .post(format!("{resource}/actions"))
            .token(bearer(&grant))
            .json(json!({"action":"installation.note","input":{"text":"side effect"},"idempotency_key":key}))
            .await;
        proposal.assert_ok();
        ids.push(proposal.json()["id"].as_i64().unwrap());
    }
    let decision = |id| format!("/developer/actions/{id}/decision");
    let rejected = f.post(&app, &decision(ids[0]), json!({"decision":"deny"})).await;
    assert_eq!(rejected["status"], "denied");
    let next = f.consent(&app, release, BASIC, f.branch, "approve").await;
    for id in ids {
        app.post(decision(id))
            .acting_as(&f.user)
            .with_session(f.session())
            .json(json!({"decision":"approve"}))
            .await
            .assert_status(409);
    }
    assert_eq!(AppNote::query().count().await?, 0);
    app.get(&resource).token(bearer(&next)).await.assert_ok();
    OrganizationMembership::query()
        .filter(OrganizationMembership::organization_id.eq(f.org) & OrganizationMembership::user_id.eq(f.user.id))
        .delete()
        .await?;
    app.get(&resource).token(bearer(&next)).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn launch_tickets_are_short_lived_single_use_and_never_bearer_tokens(app: Application) -> laravel::Result<()> {
    let f = Fixture::register(&app).await?;
    let release = f.release(&app, 1, FULL).await;
    let grant = f.consent(&app, release, FULL, f.branch, "approve").await;
    let path = base(&grant);
    let register = app
        .post(format!("{path}/extensions"))
        .token(bearer(&grant))
        .json(json!({"point":"installation.home","label":"Home","path":"/embedded"}))
        .await;
    register.assert_ok();
    let launch = format!("/developer/extensions/{}/launch", register.json()["id"]);
    let frame = app.get(&launch).acting_as(&f.user).with_session(f.session()).await;
    frame
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_header_contains("content-security-policy", "frame-src https://publisher.example");
    let html = frame.text();
    assert!(!html.contains(bearer(&grant)));
    let ticket = html.split_once("#ticket=").unwrap().1.split('"').next().unwrap();
    if std::env::var("DP_BROWSER_FRAME").as_deref() == Ok("1") {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut browser = Command::new("node")
            .arg("e2e/embedded-frame.mjs")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start embedded browser check");
        browser.stdin.take().unwrap().write_all(html.as_bytes()).unwrap();
        let output = browser.wait_with_output().unwrap();
        assert!(output.status.success());
        assert!(
            output.stdout == ticket.as_bytes(),
            "publisher did not receive the launch ticket"
        );
    }
    app.get(&path).token(ticket).await.assert_unauthorized();
    let second = f
        .post(&app, "/developer/branches", json!({"name":"Other branch"}))
        .await["id"]
        .as_i64()
        .unwrap();
    let sibling = f.consent(&app, release, FULL, second, "approve").await;
    app.post(format!("{}/launches", base(&sibling)))
        .token(bearer(&sibling))
        .json(json!({"ticket":ticket}))
        .await
        .assert_not_found();
    for expected in [200, 404] {
        app.post(format!("{path}/launches"))
            .token(bearer(&grant))
            .json(json!({"ticket":ticket}))
            .await
            .assert_status(expected);
    }
    let frame = app.get(&launch).acting_as(&f.user).with_session(f.session()).await;
    let html = frame.text();
    let ticket = html.split_once("#ticket=").unwrap().1.split('"').next().unwrap();
    app.travel(2.minutes());
    app.post(format!("{path}/launches"))
        .token(bearer(&grant))
        .json(json!({"ticket":ticket}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn paid_public_grants_require_an_independent_review_and_tenant_approval(app: Application) -> laravel::Result<()> {
    let mut author = Fixture::register_with_visibility(&app, "public").await?;
    let path = format!("/developer/apps/{}/releases", author.app_id);
    let mut terms = json!({"version":1,"api_version":"v1","scopes":BASIC,
        "description":"Synthetic paid service","price_minor":9_007_199_254_740_992_i64,"currency":"USD"});
    app.post(&path)
        .acting_as(&author.user)
        .with_session(author.session())
        .json(terms.clone())
        .await
        .assert_unprocessable();
    terms["price_minor"] = json!(1001);
    let release = author.post(&app, &path, terms).await["id"].as_i64().unwrap();
    author
        .post(&app, &format!("/developer/releases/{release}/submission"), json!({}))
        .await;
    let reviewer = User::factory().platform_admin().create().await?;
    app.post(format!("/developer/releases/{release}/review"))
        .acting_as(&reviewer)
        .with_session(json!({"mfa.verified":true}))
        .json(json!({"decision":"approve"}))
        .await
        .assert_ok();
    author.post(&app, &format!("{path}/{release}/publish"), json!({})).await;

    let user = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&user).await?.id;
    let mut tenant = Fixture {
        user,
        org,
        app_id: author.app_id,
        client: author.client.clone(),
        branch: 0,
    };
    tenant.branch = tenant
        .post(&app, "/developer/branches", json!({"name":"Tenant office"}))
        .await["id"]
        .as_i64()
        .unwrap();
    let managed_branch = tenant
        .post(&app, "/developer/branches", json!({"name":"Marketplace"}))
        .await["id"]
        .as_i64()
        .unwrap();
    let endpoint = "/developer/marketplace/installations";
    let managed = json!({"organization_id":org,"branch_id":managed_branch,"release_id":release,"generation":0,
        "client_id":tenant.client["client_id"],"name":"Local assistant","scopes":BASIC,"price_minor":1001,"currency":"USD",
        "api_version":"v1","version":1,"decision":"approve"});
    for (field, value, status) in [
        ("organization_id", json!(author.org), 403),
        ("branch_id", json!(author.branch), 404),
        ("decision", json!("deny"), 403),
        ("scopes", json!("events.read"), 409),
        ("price_minor", json!(0), 409),
        ("release_id", json!(release + 1), 409),
    ] {
        let mut changed = managed.clone();
        changed[field] = value;
        app.post(endpoint)
            .acting_as(&tenant.user)
            .with_session(tenant.session())
            .json(changed)
            .await
            .assert_status(status);
    }
    let result = tenant.post(&app, endpoint, managed.clone()).await;
    assert_eq!(result["generation"], 1);
    assert_eq!(result["branch_id"], managed_branch);
    assert!(result.get("access_token").is_none());
    app.post(endpoint)
        .acting_as(&tenant.user)
        .with_session(tenant.session())
        .json(managed)
        .await
        .assert_status(409);
    let token = tenant.consent(&app, release, BASIC, tenant.branch, "approve").await;
    let resource = base(&token);
    app.get(&resource).token(bearer(&token)).await.assert_unauthorized();
    let approval = format!("/developer/installations/{}/billing-approval", token["installation_id"]);
    let quote = json!({"release_id":release,"generation":1,"price_minor":1001,"currency":"USD"});
    let receipt = tenant.post(&app, &approval, quote.clone()).await;
    assert_eq!(receipt["developer_minor"], 901);
    assert_eq!(receipt["platform_minor"], 100);
    app.get(&resource).token(bearer(&token)).await.assert_ok();
    let dashboard = app
        .get("/developer")
        .acting_as(&tenant.user)
        .with_session(tenant.session())
        .await;
    dashboard
        .assert_ok()
        .assert_inertia()
        .equals("apps", json!([]))
        .equals("clients", json!([]))
        .equals("installed_apps.0.name", "Local assistant")
        .equals("installed_apps.0.platform_minor", 100);
    let next = tenant.consent(&app, release, BASIC, tenant.branch, "approve").await;
    app.get(&resource).token(bearer(&token)).await.assert_unauthorized();
    app.get(&resource).token(bearer(&next)).await.assert_unauthorized();
    app.post(&approval)
        .acting_as(&tenant.user)
        .with_session(tenant.session())
        .json(quote)
        .await
        .assert_status(409);
    tenant
        .post(
            &app,
            &approval,
            json!({"release_id":release,"generation":2,"price_minor":1001,"currency":"USD"}),
        )
        .await;
    app.get(&resource).token(bearer(&next)).await.assert_ok();
    // The consumer's manager is still active while the publisher is closing its account.
    update!(author.user { deletion_requested_at: Some(laravel::now().timestamp()) }).await?;
    app.get(&resource).token(bearer(&next)).await.assert_unauthorized();
    app.get("/developer/marketplace")
        .acting_as(&tenant.user)
        .with_session(tenant.session())
        .await
        .assert_ok()
        .assert_json(json!({"apps":[]}));
    update!(author.user { deletion_requested_at: None::<laravel::time::Timestamp> }).await?;
    app.get(&resource).token(bearer(&next)).await.assert_ok();
    for (status, event) in [
        ("suspended", "developer_app.suspended"),
        ("active", "developer_app.reinstated"),
    ] {
        app.post(format!("/developer/apps/{}/suspension", author.app_id))
            .acting_as(&reviewer)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({"status":status}))
            .await
            .assert_ok();
        app.get(&resource).token(bearer(&next)).await.assert_unauthorized();
        app.get("/developer")
            .acting_as(&author.user)
            .with_session(author.session())
            .await
            .assert_ok()
            .assert_inertia()
            .equals("activity.0.action", event);
    }
    Ok(())
}

#[laravel::test]
async fn request_budgets_reset_and_are_separate_from_billing(app: Application) -> laravel::Result<()> {
    let f = Fixture::register(&app).await?;
    let release = f.release(&app, 1, BASIC).await;
    let token = f.consent(&app, release, BASIC, f.branch, "approve").await;
    let target = base(&token);
    let branch = f
        .post(&app, "/developer/branches", json!({"name":"Separate budget"}))
        .await["id"]
        .as_i64()
        .unwrap();
    let sibling = f.consent(&app, release, BASIC, branch, "approve").await;
    app.freeze_time();
    for _ in 0..60 {
        app.get(&target).token(bearer(&token)).await.assert_ok();
    }
    app.get(&target).token(bearer(&token)).await.assert_status(429);
    let counter = AppRequestCounter::query().first().await?.unwrap();
    assert_eq!((counter.total, counter.denied), (61, 1));
    app.get(base(&sibling)).token(bearer(&sibling)).await.assert_ok();
    assert_eq!(AppRequestCounter::query().count().await?, 2);
    app.travel(2.minutes());
    app.get(&target).token(bearer(&token)).await.assert_ok();
    Ok(())
}
