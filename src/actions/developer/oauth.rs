//! Confidential OAuth clients, explicit consent, and short-lived scoped grants.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use laravel::db;
use laravel::http::client::reqwest::Url;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256, digest::CtOutput};

use crate::actions::developer::{grant, manager, registry};
use crate::actions::{account_deletion, audit};
use crate::models::app_oauth::{AppAuthorizationCode, AppConsentRequest};
use crate::models::developer::*;
use crate::models::{Organization, User};
use crate::support::authorization::Permission;
use crate::support::developer::{Grant, supports_version, valid_scopes};
use crate::support::tenancy::TenantContext;

const TOKEN_LIFETIME: i64 = 3600;

fn hash(value: &str) -> String {
    hex::encode(Sha256::digest(value))
}

fn secure_equal(a: &str, b: &str) -> bool {
    CtOutput::<Sha256>::from(Sha256::digest(a)) == CtOutput::<Sha256>::from(Sha256::digest(b))
}

fn opaque(prefix: &str) -> String {
    format!("{prefix}{}", laravel::str::random(48))
}

fn has_format(value: &str, prefix: &str) -> bool {
    value
        .strip_prefix(prefix)
        .is_some_and(|s| s.len() == 48 && s.bytes().all(|c| c.is_ascii_alphanumeric()))
}

fn allowed_callback(uri: &str, environment: &str) -> bool {
    if uri.len() > 2048 || !uri.bytes().all(|c| c.is_ascii_graphic() && c != b'\\') {
        return false;
    }
    let Some((scheme, rest)) = uri.split_once("://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains(['@', '%']) {
        return false;
    }
    let Ok(url) = Url::parse(uri) else { return false };
    let loopback = authority == "127.0.0.1"
        || authority
            .strip_prefix("127.0.0.1:")
            .is_some_and(|p| !p.is_empty() && p.parse::<u16>().is_ok_and(|n| n > 0));
    url.host_str().is_some()
        && url.fragment().is_none()
        && !url
            .query_pairs()
            .any(|(k, _)| matches!(k.as_ref(), "code" | "state" | "error"))
        && (scheme == "https" || (scheme == "http" && environment == "development" && loopback))
}

fn valid_verifier(value: &str) -> bool {
    (43..=128).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b))
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

fn valid_challenge(value: &str) -> bool {
    value.len() == 43 && URL_SAFE_NO_PAD.decode(value).is_ok_and(|bytes| bytes.len() == 32)
}

fn scopes_for_release(requested: &str, release: &AppRelease) -> laravel::Result<String> {
    if release.version <= 0 || requested.is_empty() || requested.len() > 1024 || !supports_version(&release.api_version)
    {
        laravel::abort!(400, "Invalid scope or version.");
    }
    let mut scopes: Vec<_> = requested.split(' ').collect();
    scopes.sort_unstable();
    if scopes.len() > 64
        || scopes.windows(2).any(|pair| pair[0] == pair[1])
        || scopes
            .iter()
            .any(|s| s.is_empty() || !release.scopes.split(' ').any(|r| r == *s))
    {
        laravel::abort!(400, "Invalid scope.");
    }
    let scope = scopes.join(" ");
    if !valid_scopes(&scope) {
        laravel::abort!(400, "Invalid scope.");
    }
    Ok(scope)
}

async fn enrolled(user: &User, session: &Session) -> laravel::Result<i64> {
    let organization_id = manager(user, session).await?;
    registry::require_author(organization_id, user.id).await?;
    Ok(organization_id)
}

pub(crate) async fn create_client(
    user: &User,
    session: &Session,
    app_id: i64,
    environment: &str,
    redirect_uri: &str,
) -> laravel::Result<serde_json::Value> {
    if !matches!(environment, "development" | "production") || !allowed_callback(redirect_uri, environment) {
        laravel::abort!(422, "Invalid environment or redirect URI.");
    }
    db::transaction(async |_| {
        let org = enrolled(user, session).await?;
        DeveloperApp::query()
            .filter(
                DeveloperApp::id.eq(app_id)
                    & DeveloperApp::developer_org_id.eq(org)
                    & DeveloperApp::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if AppClient::first_where(AppClient::app_id.eq(app_id) & AppClient::environment.eq(environment))
            .await?
            .is_some()
        {
            laravel::abort!(409, "A client already exists for this environment.");
        }
        let secret = opaque("dps_");
        let client = create!(AppClient {
            app_id,
            environment,
            client_id: opaque("dpc_"),
            secret_hash: hash(&secret),
            redirect_uri,
            generation: 1_i64,
        })
        .await?;
        audit::record(
            Some(user.id),
            Some(org),
            "developer.client.created",
            "app_client",
            Some(client.id),
        )
        .await?;
        Ok(credentials(&client, &secret))
    })
    .await
}

fn credentials(client: &AppClient, secret: &str) -> serde_json::Value {
    json!({"id":client.id, "client_id":client.client_id, "client_secret":secret, "redirect_uri":client.redirect_uri,
          "environment":client.environment, "generation":client.generation})
}

pub(crate) async fn change_client(
    user: &User,
    session: &Session,
    id: i64,
    rotate: bool,
) -> laravel::Result<serde_json::Value> {
    db::transaction(async |_| {
        let org = enrolled(user, session).await?;
        let owner = AppClient::find(id).await?.or_abort(404)?;
        DeveloperApp::query()
            .filter(
                DeveloperApp::id.eq(owner.app_id)
                    & DeveloperApp::developer_org_id.eq(org)
                    & DeveloperApp::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let mut client = AppClient::query()
            .filter(AppClient::id.eq(id) & AppClient::app_id.eq(owner.app_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let generation = client.generation.checked_add(1).or_abort(409)?;
        let (action, response) = if rotate {
            let secret = opaque("dps_");
            update!(client {
                generation,
                secret_hash: hash(&secret)
            })
            .await?;
            ("developer.client.rotated", credentials(&client, &secret))
        } else {
            update!(client { generation }).await?;
            ("developer.client.revoked", json!({"revoked":true}))
        };
        audit::record(Some(user.id), Some(org), action, "app_client", Some(id)).await?;
        Ok(response)
    })
    .await
}

/// HTML form values arrive as strings and JSON callers can use native integers.
pub(crate) fn integer<'de, D: serde::Deserializer<'de>>(input: D) -> Result<i64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Number {
        Integer(i64),
        Text(String),
    }
    match Number::deserialize(input)? {
        Number::Integer(n) => Ok(n),
        Number::Text(s) => s.parse().map_err(serde::de::Error::custom),
    }
}

#[derive(Deserialize, Serialize)]
pub(crate) struct Authorization {
    pub response_type: String,
    pub client_id: String,
    pub redirect_uri: String,
    #[serde(deserialize_with = "integer")]
    pub release_id: i64,
    #[serde(deserialize_with = "integer")]
    pub branch_id: i64,
    pub scope: String,
    pub state: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub(crate) struct ConsentScreen {
    pub app_id: i64,
    pub app_name: String,
    pub kind: String,
    pub organization_id: i64,
    pub organization_name: String,
    pub branch_id: i64,
    pub branch_name: String,
    pub release_id: i64,
    pub version: i64,
    pub environment: String,
    pub redirect_uri: String,
    pub api_version: String,
    pub price_minor: i64,
    pub currency: String,
    pub scopes: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct ConsentDetails {
    request: Authorization,
    generation: i64,
    preview_generation: i64,
    screen: ConsentScreen,
}

async fn inspect(
    input: &Authorization,
    org: i64,
    client: &AppClient,
    release: &AppRelease,
) -> laravel::Result<(ConsentScreen, i64)> {
    if client.secret_hash.is_empty() {
        laravel::abort!(404);
    }
    if input.response_type != "code"
        || input.code_challenge_method != "S256"
        || !valid_challenge(&input.code_challenge)
        || input.state.is_empty()
        || input.state.len() > 256
        || !input.state.bytes().all(|b| b.is_ascii_graphic())
        || input.redirect_uri != client.redirect_uri
        || !allowed_callback(&client.redirect_uri, &client.environment)
        || client.client_id != input.client_id
        || client.app_id != release.app_id
        || input.release_id != release.id
    {
        laravel::abort!(400, "Invalid authorization request.");
    }
    let generation = registry::consent_generation(org, client, release, input.branch_id).await?;
    let scope = scopes_for_release(&input.scope, release)?;
    let app = DeveloperApp::first_where(DeveloperApp::id.eq(client.app_id) & DeveloperApp::status.eq("active"))
        .await?
        .or_abort(404)?;
    let branch = AppBranch::first_where(AppBranch::id.eq(input.branch_id) & AppBranch::organization_id.eq(org))
        .await?
        .or_abort(404)?;
    let organization = Organization::find(org).await?.or_abort(404)?;
    Ok((
        ConsentScreen {
            app_id: app.id,
            app_name: app.name,
            kind: app.kind,
            organization_id: org,
            organization_name: organization.name,
            branch_id: branch.id,
            branch_name: branch.name,
            release_id: release.id,
            version: release.version,
            environment: client.environment.clone(),
            redirect_uri: client.redirect_uri.clone(),
            api_version: release.api_version.clone(),
            price_minor: release.price_minor,
            currency: release.currency.clone(),
            scopes: scope.split(' ').map(str::to_owned).collect(),
        },
        generation,
    ))
}

pub(crate) async fn begin(
    user: &User,
    session: &Session,
    input: Authorization,
) -> laravel::Result<(String, ConsentScreen)> {
    if !has_format(&input.client_id, "dpc_") || input.release_id <= 0 || input.branch_id <= 0 {
        laravel::abort!(400, "Invalid authorization request.");
    }
    let org = manager(user, session).await?;
    let client = AppClient::first_where(AppClient::client_id.eq(&input.client_id))
        .await?
        .or_abort(400)?;
    let release = AppRelease::first_where(AppRelease::id.eq(input.release_id) & AppRelease::app_id.eq(client.app_id))
        .await?
        .or_abort(404)?;
    let (screen, preview_generation) = inspect(&input, org, &client, &release).await?;
    let details = ConsentDetails {
        request: input,
        generation: client.generation,
        preview_generation,
        screen,
    };
    let handle = opaque("dph_");
    db::transaction(async |_| {
        // On-demand, indexed cleanup is bounded and isolated to this client.
        let now = laravel::now().timestamp();
        AppConsentRequest::query()
            .filter(AppConsentRequest::app_client_id.eq(client.id) & AppConsentRequest::expires_at.le(now))
            .order_by(AppConsentRequest::id.asc())
            .limit(32)
            .delete()
            .await?;
        AppAuthorizationCode::query()
            .filter(
                AppAuthorizationCode::app_client_id.eq(client.id)
                    & AppAuthorizationCode::expires_at.le(now)
                    & (AppAuthorizationCode::refresh_until.is_null() | AppAuthorizationCode::refresh_until.le(now)),
            )
            .order_by(AppAuthorizationCode::id.asc())
            .limit(32)
            .delete()
            .await?;
        create!(AppConsentRequest {
            app_client_id: client.id,
            user_id: user.id,
            organization_id: org,
            handle_hash: hash(&handle),
            session_hash: hash(&session.id()),
            details: serde_json::to_string(&details)?,
            expires_at: (laravel::now() + 10.minutes()).timestamp(),
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok((handle, details.screen))
}

pub(crate) async fn decide(user: &User, session: &Session, handle: &str, approve: bool) -> laravel::Result<String> {
    if !has_format(handle, "dph_") {
        laravel::abort!(400, "Invalid consent handle.");
    }
    db::transaction_with_attempts(3, async |_| {
        let org = manager(user, session).await?;
        let pending = AppConsentRequest::query()
            .filter(
                AppConsentRequest::handle_hash.eq(hash(handle))
                    & AppConsentRequest::session_hash.eq(hash(&session.id()))
                    & AppConsentRequest::user_id.eq(user.id)
                    & AppConsentRequest::organization_id.eq(org),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(400)?;
        if pending.expires_at <= laravel::now().timestamp() {
            laravel::abort!(400, "Expired consent.");
        }
        let details: ConsentDetails = serde_json::from_str(&pending.details)?;
        let client = AppClient::query()
            .filter(AppClient::id.eq(pending.app_client_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(400)?;
        if details.generation != client.generation || client.redirect_uri != details.screen.redirect_uri {
            laravel::abort!(409, "Client changed. Start a new authorization.");
        }
        pending.delete().await?;
        if !approve {
            audit::record(
                Some(user.id),
                Some(org),
                "developer.consent.denied",
                "app_client",
                Some(client.id),
            )
            .await?;
            return callback(&client.redirect_uri, "error", "access_denied", &details.request.state);
        }
        let release = AppRelease::query()
            .filter(AppRelease::id.eq(details.screen.release_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let (screen, generation) = inspect(&details.request, org, &client, &release).await?;
        if details.screen != screen || details.preview_generation != generation {
            laravel::abort!(409, "Consent details changed. Review a new request.");
        }
        let scopes = screen.scopes.join(" ");
        let installation = registry::install(org, user.id, &client, &release, screen.branch_id, &scopes).await?;
        if Some(installation.generation) != details.preview_generation.checked_add(1)
            || installation.app_client_id != client.id
            || installation.release_id != release.id
            || installation.app_id != client.app_id
            || installation.organization_id != org
            || installation.branch_id != screen.branch_id
            || installation.status != "active"
            || installation.scopes != scopes
        {
            laravel::abort!(409, "Installation does not match this consent.");
        }
        let code = opaque("dpa_");
        create!(AppAuthorizationCode {
            app_client_id: client.id,
            app_installation_id: installation.id,
            client_generation: client.generation,
            installation_generation: installation.generation,
            code_hash: hash(&code),
            token_hash: None::<String>,
            refresh_hash: None::<String>,
            refresh_until: None::<laravel::time::Timestamp>,
            code_challenge: &details.request.code_challenge,
            redirect_uri: &client.redirect_uri,
            scopes: &scopes,
            api_version: &release.api_version,
            exchanged: false,
            expires_at: (laravel::now() + 5.minutes()).timestamp(),
        })
        .await?;
        audit::record(
            Some(user.id),
            Some(org),
            "developer.consent.approved",
            "app_installation",
            Some(installation.id),
        )
        .await?;
        callback(&client.redirect_uri, "code", &code, &details.request.state)
    })
    .await
}

fn callback(uri: &str, key: &str, value: &str, state: &str) -> laravel::Result<String> {
    let mut fields = Url::parse("http://127.0.0.1/")?;
    fields
        .query_pairs_mut()
        .append_pair(key, value)
        .append_pair("state", state);
    let separator = if uri.ends_with('?') || uri.ends_with('&') && uri.contains('?') {
        ""
    } else if uri.contains('?') {
        "&"
    } else {
        "?"
    };
    Ok(format!("{uri}{separator}{}", fields.query().or_abort(500)?))
}

#[derive(Deserialize)]
pub(crate) struct Exchange {
    pub grant_type: String,
    pub code: String,
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub code_verifier: String,
}

async fn authenticated_client(id: &str, secret: &str) -> laravel::Result<AppClient> {
    if !has_format(id, "dpc_") || !has_format(secret, "dps_") {
        laravel::abort!(401);
    }
    let client = AppClient::query()
        .filter(AppClient::client_id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(401)?;
    if !secure_equal(&hash(secret), &client.secret_hash) {
        laravel::abort!(401);
    }
    Ok(client)
}

pub(crate) async fn exchange(input: Exchange) -> laravel::Result<serde_json::Value> {
    if input.grant_type != "authorization_code" {
        laravel::abort!(422);
    }
    if !has_format(&input.code, "dpa_") || !valid_verifier(&input.code_verifier) || input.redirect_uri.len() > 2048 {
        laravel::abort!(400);
    }
    let result = db::transaction_with_attempts(3, async |_| {
        let client = authenticated_client(&input.client_id, &input.client_secret).await?;
        let mut code = AppAuthorizationCode::query()
            .filter(
                AppAuthorizationCode::code_hash.eq(hash(&input.code))
                    & AppAuthorizationCode::app_client_id.eq(client.id),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(400)?;
        if code.client_generation != client.generation
            || code.expires_at <= laravel::now().timestamp()
            || input.redirect_uri != code.redirect_uri
            || input.redirect_uri != client.redirect_uri
            || !secure_equal(&challenge(&input.code_verifier), &code.code_challenge)
        {
            laravel::abort!(400);
        }
        let install = AppInstallation::query()
            .filter(
                AppInstallation::id.eq(code.app_installation_id)
                    & AppInstallation::app_client_id.eq(client.id)
                    & AppInstallation::app_id.eq(client.app_id)
                    & AppInstallation::generation.eq(code.installation_generation)
                    & AppInstallation::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(400)?;
        if code.exchanged {
            // Commit revocation on authenticated replay, then return invalid_grant outside the transaction.
            if code.token_hash.is_some() {
                update!(code {
                    token_hash: None::<String>,
                    refresh_hash: None::<String>
                })
                .await?;
                audit::record(
                    None,
                    Some(install.organization_id),
                    "developer.token.replayed",
                    "app_installation",
                    Some(install.id),
                )
                .await?;
            }
            return Ok(None);
        }
        let release = AppRelease::find(install.release_id).await?.or_abort(400)?;
        if release.api_version != code.api_version || scopes_for_release(&code.scopes, &release)? != install.scopes {
            laravel::abort!(400);
        }
        // Billing approval follows installation. Resource access always checks the full live grant.
        registry::eligible(install.organization_id, &client, &release, install.branch_id).await?;
        let approver = User::find(install.approved_by).await?.or_abort(400)?;
        let tenant = TenantContext::for_user(&approver, install.organization_id)
            .await?
            .or_abort(400)?;
        if approver.deletion_requested_at.is_some()
            || approver.email_verified_at.is_none()
            || tenant.organization.deletion_requested_at.is_some()
            || account_deletion::closes_with_owner(&tenant.organization).await?
            || !tenant.can_permission(Permission::ApiManage)
        {
            laravel::abort!(400);
        }
        let token = opaque("dpt_");
        let refresh = opaque("dpr_");
        update!(code {
            exchanged: true,
            refresh_hash: Some(hash(&refresh)),
            refresh_until: Some((laravel::now() + 30.days()).timestamp()),
            token_hash: Some(hash(&token)),
            expires_at: (laravel::now() + TOKEN_LIFETIME.seconds()).timestamp(),
        })
        .await?;
        audit::record(
            None,
            Some(install.organization_id),
            "developer.token.issued",
            "app_installation",
            Some(install.id),
        )
        .await?;
        Ok(Some(json!({
            "access_token": token, "refresh_token": refresh,
            "token_type": "Bearer",
            "expires_in": TOKEN_LIFETIME,
            "scope": code.scopes,
            "organization_id": install.organization_id,
            "branch_id": install.branch_id,
            "installation_id": install.id,
            "api_version": code.api_version,
        })))
    })
    .await?;
    result.or_abort(400)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Renewal {
    grant_type: String,
    client_id: String,
    client_secret: String,
    refresh_token: String,
}

pub(crate) async fn renew(input: Renewal) -> laravel::Result<serde_json::Value> {
    if input.grant_type != "refresh_token" || !has_format(&input.refresh_token, "dpr_") {
        laravel::abort!(400);
    }
    db::transaction_with_attempts(3, async |_| {
        let client = authenticated_client(&input.client_id, &input.client_secret).await?;
        let mut record = AppAuthorizationCode::query()
            .filter(
                AppAuthorizationCode::app_client_id.eq(client.id)
                    & AppAuthorizationCode::client_generation.eq(client.generation)
                    & AppAuthorizationCode::exchanged.eq(true)
                    & AppAuthorizationCode::refresh_hash.eq(Some(hash(&input.refresh_token))),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(400)?;
        if record.token_hash.is_none() || record.refresh_until.is_none_or(|t| t <= laravel::now().timestamp()) {
            laravel::abort!(400);
        }
        let live = grant(record.app_installation_id, record.installation_generation)
            .await?
            .or_abort(400)?;
        if live.app_id != client.app_id
            || live.environment != client.environment
            || live.api_version != record.api_version
            || !supports_version(&record.api_version)
            || !valid_scopes(&record.scopes)
            || !record.scopes.split(' ').all(|s| live.allows(s))
        {
            laravel::abort!(400);
        }
        let token = opaque("dpt_");
        let refresh = opaque("dpr_");
        update!(record {
            token_hash: Some(hash(&token)),
            refresh_hash: Some(hash(&refresh)),
            expires_at: (laravel::now() + TOKEN_LIFETIME.seconds()).timestamp(),
        })
        .await?;
        audit::record(
            None,
            Some(live.organization_id),
            "developer.token.refreshed",
            "app_installation",
            Some(live.installation_id),
        )
        .await?;
        Ok(
            json!({"access_token":token, "refresh_token":refresh, "token_type":"Bearer","expires_in":TOKEN_LIFETIME,
            "scope":record.scopes,"organization_id":live.organization_id,"branch_id":live.branch_id,
            "installation_id":live.installation_id,"api_version":record.api_version}),
        )
    })
    .await
}

pub(crate) async fn revoke(client_id: &str, secret: &str, token: &str) -> laravel::Result<()> {
    if token.is_empty() || token.len() > 256 {
        laravel::abort!(400);
    }
    db::transaction(async |_| {
        let client = authenticated_client(client_id, secret).await?;
        let record = AppAuthorizationCode::query()
            .filter(
                AppAuthorizationCode::app_client_id.eq(client.id)
                    & (AppAuthorizationCode::token_hash.eq(Some(hash(token)))
                        | AppAuthorizationCode::refresh_hash.eq(Some(hash(token)))),
            )
            .lock_for_update()
            .first()
            .await?;
        if let Some(mut record) = record {
            let installation = AppInstallation::find(record.app_installation_id).await?.or_abort(400)?;
            update!(record {
                token_hash: None::<String>,
                refresh_hash: None::<String>
            })
            .await?;
            audit::record(
                None,
                Some(installation.organization_id),
                "developer.token.revoked",
                "app_installation",
                Some(installation.id),
            )
            .await?;
        }
        Ok(())
    })
    .await
}

/// Resolve only a platform bearer credential. Every request rechecks live tenant, release,
/// installation, billing and client authority. Route handlers must also authorize the target path and scope.
pub async fn authenticate(request: &Request) -> laravel::Result<Grant> {
    let token = request.bearer_token().filter(|t| has_format(t, "dpt_")).or_abort(401)?;
    let record = AppAuthorizationCode::first_where(
        AppAuthorizationCode::token_hash.eq(Some(hash(token)))
            & AppAuthorizationCode::exchanged.eq(true)
            & AppAuthorizationCode::expires_at.gt(laravel::now().timestamp()),
    )
    .await?
    .or_abort(401)?;
    let client = AppClient::first_where(
        AppClient::id.eq(record.app_client_id) & AppClient::generation.eq(record.client_generation),
    )
    .await?
    .or_abort(401)?;
    let mut live = grant(record.app_installation_id, record.installation_generation)
        .await?
        .or_abort(401)?;
    if live.app_id != client.app_id
        || live.environment != client.environment
        || live.api_version != record.api_version
        || !supports_version(&record.api_version)
        || !valid_scopes(&record.scopes)
        || !record.scopes.split(' ').all(|scope| live.allows(scope))
    {
        laravel::abort!(401);
    }
    live.scopes = record.scopes;
    Ok(live)
}
