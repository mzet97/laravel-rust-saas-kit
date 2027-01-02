#![cfg(feature = "developer-platform")]

use app::actions::tenancy::ensure_initial_organization;
use app::models::User;
use app::models::developer::*;
use laravel::http::client::reqwest::Url;
use laravel::model::{create, update};
use laravel::testing::{TestResponse, prelude::*};
use serde_json::Value;

const CALLBACK: &str = "https://127.0.0.1/callback?fixture=1";
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
const TOKEN: &str = "/api/platform/oauth/token";
const REVOKE: &str = "/api/platform/oauth/revoke";

struct Fixture {
    owner: User,
    org: i64,
    branch: i64,
    release: i64,
    app_id: i64,
    credentials: Value,
}

impl Fixture {
    async fn create(app: &Application) -> laravel::Result<Self> {
        let owner = User::factory().create().await?;
        let org = ensure_initial_organization(&owner).await?.id;
        create!(DeveloperAccount {
            user_id: owner.id,
            organization_id: org
        })
        .await?;
        let service = create!(DeveloperApp {
            developer_org_id: org,
            name: "Synthetic service",
            visibility: "private",
            kind: "service",
            status: "active"
        })
        .await?;
        let branch = create!(AppBranch {
            organization_id: org,
            name: "Synthetic branch"
        })
        .await?;
        let release = create!(AppRelease {
            app_id: service.id,
            version: 1_i64,
            api_version: "v1",
            scopes: "installation.read",
            status: "released",
            description: "Test release",
            price_minor: 0_i64,
            currency: "USD",
        })
        .await?;
        let response = app
            .post("/developer/clients")
            .acting_as(&owner)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({"app_id":service.id, "environment":"production", "redirect_uri":CALLBACK}))
            .await;
        response
            .assert_status(201)
            .assert_header("cache-control", "no-store, private");
        Ok(Self {
            owner,
            org,
            branch: branch.id,
            release: release.id,
            app_id: service.id,
            credentials: response.json(),
        })
    }

    fn authorize_path(&self) -> String {
        let mut url = Url::parse("http://127.0.0.1/developer/authorize").unwrap();
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", self.credentials["client_id"].as_str().unwrap())
            .append_pair("redirect_uri", CALLBACK)
            .append_pair("release_id", &self.release.to_string())
            .append_pair("branch_id", &self.branch.to_string())
            .append_pair("scope", "installation.read")
            .append_pair("state", "fixture+state")
            .append_pair("code_challenge", CHALLENGE)
            .append_pair("code_challenge_method", "S256");
        format!("{}?{}", url.path(), url.query().unwrap())
    }

    async fn screen(&self, app: &Application) -> (TestResponse, String) {
        let response = app
            .get(self.authorize_path())
            .acting_as(&self.owner)
            .with_session(json!({"mfa.verified":true}))
            .await;
        let page = response.assert_ok().assert_inertia();
        page.component("Developer/Consent")
            .equals("organization_id", self.org)
            .equals("branch_id", self.branch)
            .equals("scopes", json!(["installation.read"]))
            .equals("redirect_uri", CALLBACK);
        let handle = page.prop("consent_id").unwrap().as_str().unwrap().to_owned();
        (response, handle)
    }

    async fn decision(&self, app: &Application, screen: &TestResponse, handle: &str, decision: &str) -> TestResponse {
        app.post("/developer/authorize")
            .acting_as(&self.owner)
            .with_cookies_from(screen)
            .json(json!({"consent_id":handle,"decision":decision}))
            .await
    }

    async fn code(&self, app: &Application) -> String {
        let (screen, handle) = self.screen(app).await;
        let redirect = self.decision(app, &screen, &handle, "approve").await;
        redirect.assert_redirect();
        let callback = Url::parse(redirect.header("location").unwrap()).unwrap();
        assert_eq!(callback.path(), "/callback");
        assert!(
            callback
                .query_pairs()
                .any(|(k, v)| k == "state" && v == "fixture+state")
        );
        callback
            .query_pairs()
            .find(|(k, _)| k == "code")
            .unwrap()
            .1
            .into_owned()
    }

    fn exchange(&self, code: &str) -> Value {
        json!({"grant_type":"authorization_code", "code":code, "client_id":self.credentials["client_id"],
            "client_secret":self.credentials["client_secret"], "redirect_uri":CALLBACK, "code_verifier":VERIFIER})
    }

    async fn post_as_owner(&self, app: &Application, path: &str) -> TestResponse {
        app.post(path)
            .acting_as(&self.owner)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({}))
            .await
    }

    fn client_path(&self, operation: &str) -> String {
        format!("/developer/clients/{}/{operation}", self.credentials["id"])
    }
}

#[laravel::test]
async fn consent_requires_current_session_and_only_one_decision(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    let (screen, handle) = f.screen(&app).await;
    app.post("/developer/authorize")
        .acting_as(&f.owner)
        .with_session(json!({"mfa.verified":true}))
        .json(json!({"consent_id":handle,"decision":"approve"}))
        .await
        .assert_status(400);
    let deny = f.decision(&app, &screen, &handle, "deny").await;
    deny.assert_redirect_contains("error=access_denied");
    assert!(
        Url::parse(deny.header("location").unwrap())?
            .query_pairs()
            .any(|(k, v)| k == "state" && v == "fixture+state")
    );
    f.decision(&app, &screen, &handle, "approve").await.assert_status(400);
    assert!(
        AppInstallation::first_where(AppInstallation::app_id.eq(f.app_id))
            .await?
            .is_none()
    );

    let (expired, id) = f.screen(&app).await;
    app.travel(11.minutes());
    f.decision(&app, &expired, &id, "approve").await.assert_status(400);
    Ok(())
}

#[laravel::test]
async fn token_exchange_binds_client_callback_verifier_and_cannot_be_replayed(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    let code = f.code(&app).await;
    let payload = f.exchange(&code);
    let mut invalid = payload.clone();
    invalid["redirect_uri"] = json!(format!("{CALLBACK}/"));
    app.post(TOKEN)
        .json(&invalid)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");
    invalid = payload.clone();
    invalid["code_verifier"] = json!("z".repeat(43));
    app.post(TOKEN)
        .json(&invalid)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    let token_response = app.post(TOKEN).form(&payload).await;
    token_response
        .assert_ok()
        .assert_json_path("scope", "installation.read")
        .assert_json_path("api_version", "v1")
        .assert_json_path("organization_id", f.org)
        .assert_json_path("branch_id", f.branch);
    let body = token_response.json();
    let resource = format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        f.org, f.branch, body["installation_id"]
    );
    let token = body["access_token"].as_str().unwrap();
    app.get(&resource).token(token).await.assert_ok();
    app.post(TOKEN).json(&payload).await.assert_status(400);
    app.get(&resource).token(token).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn rotation_and_client_revocation_invalidate_pending_and_issued_credentials(
    app: Application,
) -> laravel::Result<()> {
    let mut f = Fixture::create(&app).await?;
    let code = f.code(&app).await;
    let old = f.exchange(&code);
    let rotated = f.post_as_owner(&app, &f.client_path("rotate")).await;
    rotated.assert_ok().assert_json_path("generation", 2);
    f.credentials = rotated.json();
    app.post(TOKEN)
        .json(old)
        .await
        .assert_json_path("error", "invalid_client");
    app.post(TOKEN)
        .json(f.exchange(&code))
        .await
        .assert_json_path("error", "invalid_grant");
    let next = f.code(&app).await;
    let token = app.post(TOKEN).json(f.exchange(&next)).await;
    token.assert_ok();
    let body = token.json();
    let bearer = body["access_token"].as_str().unwrap();
    let resource = format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        f.org, f.branch, body["installation_id"]
    );
    app.get(&resource).token(bearer).await.assert_ok();
    f.post_as_owner(&app, &f.client_path("revoke")).await.assert_ok();
    app.get(&resource).token(bearer).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn credential_changes_and_revocation_are_limited_to_owning_client(app: Application) -> laravel::Result<()> {
    let first = Fixture::create(&app).await?;
    let other = Fixture::create(&app).await?;
    other
        .post_as_owner(&app, &first.client_path("rotate"))
        .await
        .assert_not_found();
    other
        .post_as_owner(&app, &first.client_path("revoke"))
        .await
        .assert_not_found();
    let code = first.code(&app).await;
    app.post(TOKEN).json(other.exchange(&code)).await.assert_status(400);
    let issued = app.post(TOKEN).json(first.exchange(&code)).await;
    issued.assert_ok();
    let payload = issued.json();
    let token = payload["access_token"].as_str().unwrap();
    let resource = format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        first.org, first.branch, payload["installation_id"]
    );
    app.post(REVOKE).json(json!({"client_id":other.credentials["client_id"],"client_secret":other.credentials["client_secret"],"token":token})).await.assert_ok();
    app.get(&resource).token(token).await.assert_ok();
    for _ in 0..2 {
        app.post(REVOKE).form(json!({"client_id":first.credentials["client_id"],"client_secret":first.credentials["client_secret"],"token":token})).await.assert_ok();
    }
    app.get(&resource).token(token).await.assert_unauthorized();
    Ok(())
}

#[laravel::test]
async fn expiry_and_installation_generation_reject_outstanding_codes(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    let expired = f.code(&app).await;
    app.travel(6.minutes());
    app.post(TOKEN).json(f.exchange(&expired)).await.assert_status(400);
    let old = f.code(&app).await;
    let fresh = f.code(&app).await;
    app.post(TOKEN).json(f.exchange(&old)).await.assert_status(400);
    let response = app.post(TOKEN).json(f.exchange(&fresh)).await;
    response.assert_ok();
    let body = response.json();
    let path = format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        f.org, f.branch, body["installation_id"]
    );
    app.travel(61.minutes());
    app.get(path)
        .token(body["access_token"].as_str().unwrap())
        .await
        .assert_unauthorized();
    let refresh = |grant: &Value| {
        json!({"grant_type":"refresh_token","client_id":f.credentials["client_id"],
        "client_secret":f.credentials["client_secret"],"refresh_token":grant["refresh_token"]})
    };
    let rotated = app.post(TOKEN).json(refresh(&body)).await;
    rotated.assert_ok();
    app.travel(31.days());
    app.post(TOKEN).json(refresh(&rotated.json())).await.assert_status(400);
    Ok(())
}

#[laravel::test]
async fn stale_consent_cannot_reverse_an_uninstall(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    let (screen, handle) = f.screen(&app).await;
    let code = f.code(&app).await;
    let issued = app.post(TOKEN).json(f.exchange(&code)).await;
    issued.assert_ok();
    let id = issued.json()["installation_id"].as_i64().unwrap();
    app.delete(format!("/developer/installations/{id}"))
        .acting_as(&f.owner)
        .with_session(json!({"mfa.verified":true}))
        .await
        .assert_ok();
    f.decision(&app, &screen, &handle, "approve").await.assert_status(409);
    assert_eq!(AppInstallation::find_or_fail(id).await?.status, "uninstalled");
    Ok(())
}

#[laravel::test]
async fn credentials_require_enrollment_and_active_app_and_exact_callback(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    for uri in [
        "http://localhost/callback",
        "http://127.1/callback",
        "http://127.0.0.1.example/callback",
        "http://user@127.0.0.1/callback",
        "https://127.0.0.1/callback#state",
    ] {
        app.post("/developer/clients")
            .acting_as(&f.owner)
            .with_session(json!({"mfa.verified":true}))
            .json(json!({
                "app_id":f.app_id,"environment":"development","redirect_uri":uri
            }))
            .await
            .assert_status(422);
    }
    app.post("/developer/clients")
        .acting_as(&f.owner)
        .with_session(json!({"mfa.verified":true}))
        .json(json!({
            "app_id":f.app_id,"environment":"development","redirect_uri":"http://127.0.0.1:18081/callback"
        }))
        .await
        .assert_status(201);
    let mut service = DeveloperApp::find_or_fail(f.app_id).await?;
    update!(service { status: "suspended" }).await?;
    f.post_as_owner(&app, &f.client_path("rotate")).await.assert_not_found();
    update!(service { status: "active" }).await?;
    DeveloperAccount::first_where(DeveloperAccount::user_id.eq(f.owner.id))
        .await?
        .unwrap()
        .delete()
        .await?;
    f.post_as_owner(&app, &f.client_path("revoke")).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn renewal_rotates_both_tokens_and_checks_current_installation(app: Application) -> laravel::Result<()> {
    let f = Fixture::create(&app).await?;
    let code = f.code(&app).await;
    let first = app.post(TOKEN).json(f.exchange(&code)).await.json();
    let refresh = |grant: &Value| {
        json!({"grant_type":"refresh_token", "client_id":f.credentials["client_id"],
        "client_secret":f.credentials["client_secret"],"refresh_token":grant["refresh_token"]})
    };
    let resource = format!(
        "/api/platform/v1/organizations/{}/branches/{}/installations/{}",
        f.org, f.branch, first["installation_id"]
    );
    let mut broader = refresh(&first);
    broader["scope"] = json!("actions.invoke");
    app.post(TOKEN).json(broader).await.assert_status(400);
    let renewed = app.post(TOKEN).form(refresh(&first)).await;
    renewed.assert_ok();
    let next = renewed.json();
    for field in [
        "organization_id",
        "branch_id",
        "installation_id",
        "scope",
        "api_version",
    ] {
        assert_eq!(first[field], next[field]);
    }
    assert_ne!(first["refresh_token"], next["refresh_token"]);
    app.post(TOKEN).json(refresh(&first)).await.assert_status(400);
    app.get(&resource)
        .token(first["access_token"].as_str().unwrap())
        .await
        .assert_unauthorized();
    app.get(&resource)
        .token(next["access_token"].as_str().unwrap())
        .await
        .assert_ok();
    app.post(REVOKE).json(json!({"client_id":f.credentials["client_id"],"client_secret":f.credentials["client_secret"],"token":next["refresh_token"]})).await.assert_ok();
    app.post(TOKEN).json(refresh(&next)).await.assert_status(400);
    app.get(&resource)
        .token(next["access_token"].as_str().unwrap())
        .await
        .assert_unauthorized();
    Ok(())
}
