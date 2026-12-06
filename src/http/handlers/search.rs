use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Organization, OrganizationMembership, Project, StoredFile, User};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;

#[laravel::query]
/// Search query.
pub struct SearchQuery {
    #[serde(default)]
    /// Q.
    pub q: String,
}

async fn run_search(
    user: &User,
    tenant: &TenantContext,
    raw_query: &str,
    api_key_bound_org_id: Option<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    let q = raw_query.trim().to_string();

    if q.is_empty() {
        return Ok(Json(json!({ "projects": [], "files": [], "organizations": [] })));
    }

    let org_id = tenant.organization.id;
    let can_projects = tenant.can_permission(Permission::ProjectsRead);
    let can_files = tenant.can_permission(Permission::FilesRead);
    let user_id = user.id;

    let projects_fut = async {
        if can_projects {
            Project::query()
                .filter(Project::organization_id.eq(org_id) & Project::name.contains(&q))
                .order_by(Project::id.desc())
                .limit(20)
                .get()
                .await
        } else {
            Ok(Vec::new())
        }
    };

    let files_fut = async {
        if can_files {
            StoredFile::query()
                .filter(StoredFile::organization_id.eq(org_id) & StoredFile::name.contains(&q))
                .order_by(StoredFile::id.desc())
                .limit(20)
                .get()
                .await
        } else {
            Ok(Vec::new())
        }
    };

    let orgs_fut = async {
        if let Some(bound_org_id) = api_key_bound_org_id {
            return Organization::query()
                .filter(Organization::id.eq(bound_org_id) & Organization::name.contains(&q))
                .limit(1)
                .get()
                .await;
        }

        let memberships = OrganizationMembership::query()
            .filter(OrganizationMembership::user_id.eq(user_id))
            .get()
            .await?;
        let organization_ids: Vec<i64> = memberships.iter().map(|m| m.organization_id).collect();
        if organization_ids.is_empty() {
            return Ok(Vec::new());
        }

        Organization::query()
            .filter(Organization::id.is_in(organization_ids) & Organization::name.contains(&q))
            .order_by(Organization::id.desc())
            .limit(20)
            .get()
            .await
    };

    let (projects, files, organizations) = tokio::try_join!(projects_fut, files_fut, orgs_fut)?;

    Ok(Json(json!({
        "projects": projects,
        "files": files,
        "organizations": organizations,
    })))
}

/// Tenant- and RBAC-filtered API search (SPEC-019). Filters are applied in
/// the queries themselves — results, snippets and counts can never
/// include foreign tenants.
pub async fn api_search(
    user: Authenticated<User>,
    Query(search): Query<SearchQuery>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let bound_org_id = TenantContext::api_key_organization_id(&user, &request).await?;
    let tenant = match bound_org_id {
        Some(organization_id) => match TenantContext::for_user(&user, organization_id).await? {
            Some(context) => context,
            None => laravel::abort!(403, "You no longer belong to this API key's organization."),
        },
        None => TenantContext::initial_for_user(&user).await?,
    };
    run_search(&user, &tenant, &search.q, bound_org_id).await
}

/// Tenant- and RBAC-filtered web session search honoring the active
/// organization selected in the switcher.
pub async fn web_search(
    user: Authenticated<User>,
    session: Session,
    Query(search): Query<SearchQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = TenantContext::from_session(&user, &session).await?;
    run_search(&user, &tenant, &search.q, None).await
}
