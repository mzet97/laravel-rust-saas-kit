//! A host renders a sandboxed frame on a separate registered origin.
//! A short-lived ticket in the fragment conveys no authority on its own.
use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::client::reqwest::Url;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Target, authorize};
use crate::actions::{audit, developer};
use crate::models::User;
use crate::models::developer::{AppClient, AppExtension, AppInstallation};
use crate::support::developer::{Grant, host};

fn allows(grant: &Grant, point: &str) -> bool {
    host().extension_scope(point).is_some_and(|scope| grant.allows(scope))
}

fn safe_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains("..")
        && path
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'/' | b'-' | b'.' | b'_'))
}

pub async fn index(Params(target): Params<Target>, request: Request) -> laravel::Result<Json<Value>> {
    let actor = authorize(&request, target, "extensions.read").await?;
    let items = AppExtension::query()
        .filter(AppExtension::installation_id.eq(actor.installation_id) & AppExtension::generation.eq(actor.generation))
        .order_by(AppExtension::id.desc())
        .limit(100)
        .get()
        .await?;
    Ok(Json(json!(
        items.iter().filter(|e| allows(&actor, &e.point)).collect::<Vec<_>>()
    )))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewExtension {
    #[validate(required, max_length(80))]
    point: String,
    #[validate(required, max_length(80))]
    label: String,
    #[validate(required, max_length(256))]
    path: String,
}

pub async fn store(Params(target): Params<Target>, form: ValidRequest<NewExtension>) -> laravel::Result<Json<Value>> {
    let (input, request) = form.into_parts();
    let actor = authorize(&request, target, "extensions.write").await?;
    if !actor.allows("extensions.read") || !allows(&actor, &input.point) {
        laravel::abort!(403);
    }
    if !safe_path(&input.path) {
        laravel::abort!(422);
    }
    db::transaction(async |_| {
        let install = AppInstallation::query()
            .filter(
                AppInstallation::id.eq(actor.installation_id)
                    & AppInstallation::generation.eq(actor.generation)
                    & AppInstallation::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(401)?;
        if AppExtension::first_where(
            AppExtension::installation_id.eq(install.id)
                & AppExtension::generation.eq(actor.generation)
                & AppExtension::point.eq(&input.point),
        )
        .await?
        .is_some()
        {
            laravel::abort!(409);
        }
        let extension = create!(AppExtension {
            installation_id: install.id,
            generation: actor.generation,
            point: input.point,
            label: input.label,
            path: input.path,
        })
        .await?;
        audit::record(
            None,
            Some(install.organization_id),
            "app.extension.created",
            "app_extension",
            Some(extension.id),
        )
        .await?;
        Ok(Json(json!(extension)))
    })
    .await
}

pub async fn destroy(
    Params((version, org, branch, installation, id)): Params<(String, i64, i64, i64, i64)>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let actor = authorize(&request, (version, org, branch, installation), "extensions.write").await?;
    let extension = AppExtension::first_where(
        AppExtension::id.eq(id)
            & AppExtension::installation_id.eq(installation)
            & AppExtension::generation.eq(actor.generation),
    )
    .await?
    .or_abort(404)?;
    if !actor.allows("extensions.read") || !allows(&actor, &extension.point) {
        laravel::abort!(403);
    }
    extension.delete().await?;
    audit::record(None, Some(org), "app.extension.deleted", "app_extension", Some(id)).await?;
    Ok(Json(json!({"deleted":1})))
}

pub async fn launch(user: Authenticated<User>, session: Session, Params(id): Params<i64>) -> laravel::Result<Response> {
    let org = developer::manager(&user, &session).await?;
    let extension = AppExtension::find(id).await?.or_abort(404)?;
    let actor = developer::grant(extension.installation_id, extension.generation)
        .await?
        .or_abort(404)?;
    if actor.organization_id != org
        || !actor.allows("extensions.read")
        || !allows(&actor, &extension.point)
        || !safe_path(&extension.path)
    {
        laravel::abort!(404);
    }
    let install = AppInstallation::find_or_fail(actor.installation_id).await?;
    let client = AppClient::find_or_fail(install.app_client_id).await?;
    let url = Url::parse(&client.redirect_uri).map_err(|_| laravel::abort(422))?;
    let origin = url.origin().ascii_serialization();
    let host_url = Url::parse(&laravel::config().app.url).map_err(|_| laravel::abort(500))?;
    if url.origin() == host_url.origin()
        || url.host_str() == host_url.host_str()
        || url.scheme() != "https"
        || url.host_str().is_none()
    {
        laravel::abort!(422, "Choose a separate HTTPS app host for embedding.");
    }
    let ticket = laravel::str::random(64);
    let hash = hex::encode(Sha256::digest(ticket.as_bytes()));
    let generation = actor.generation;
    let client_generation = client.generation;
    let now = laravel::now().timestamp().as_second();
    let expires = now + 60;
    db::query!("DELETE FROM app_launches WHERE expires<={now}")
        .delete()
        .await?;
    db::query!(
        "INSERT INTO app_launches (extension_id,ticket_hash,generation,client_generation,expires,created_at,updated_at)
                VALUES ({id},{hash},{generation},{client_generation},{expires},CURRENT_TIMESTAMP,CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    audit::record(
        Some(user.id),
        Some(org),
        "app.extension.launched",
        "app_extension",
        Some(id),
    )
    .await?;
    let path = extension.path;
    let html = format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Embedded application</title><body><a href="/developer">Return to developer platform</a>
<iframe title="Installed application" width="100%" height="720" referrerpolicy="no-referrer" sandbox="allow-scripts allow-forms" src="{origin}{path}#ticket={ticket}"></iframe></body></html>"#
    );
    Ok(html
        .with_header("content-type", "text/html; charset=utf-8")
        .with_header("cache-control", "no-store, private")
        .with_header(
            "content-security-policy",
            format!(
                "default-src 'none'; frame-src {origin}; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"
            ),
        )
        .with_header("referrer-policy", "no-referrer"))
}

#[laravel::input]
#[validate(anyone)]
pub struct Launch {
    #[validate(required, max_length(64))]
    ticket: String,
}

pub async fn redeem(Params(target): Params<Target>, form: ValidRequest<Launch>) -> laravel::Result<Json<Value>> {
    let (input, request) = form.into_parts();
    let actor = authorize(&request, target, "extensions.read").await?;
    let hash = hex::encode(Sha256::digest(input.ticket.as_bytes()));
    let now = laravel::now().timestamp().as_second();
    let installation = actor.installation_id;
    let generation = actor.generation;
    let point = db::query!(
        "DELETE FROM app_launches l USING app_extensions e, app_installations i, app_clients c
      WHERE l.extension_id=e.id AND e.installation_id={installation} AND e.generation={generation}
      AND i.id=e.installation_id AND i.generation=l.generation AND i.status='active'
      AND c.id=i.app_client_id AND c.generation=l.client_generation
      AND l.generation={generation} AND l.ticket_hash={hash} AND l.expires>{now} RETURNING e.point"
    )
    .scalar::<String>()
    .await?
    .or_abort(404)?;
    if !allows(&actor, &point) {
        laravel::abort!(403);
    }
    Ok(Json(
        json!({"point":point,"organization_id":actor.organization_id,"branch_id":actor.branch_id,"installation_id":installation}),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn launch_paths_stay_on_registered_origin() {
        assert!(super::safe_path("/apps/home-1"));
        for bad in [
            "//other.host",
            "/../redirect",
            "/\\other",
            "/%2fother",
            "/x#ticket=stolen",
            "/x\"",
        ] {
            assert!(!super::safe_path(bad));
        }
    }
}
