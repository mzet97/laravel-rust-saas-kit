use laravel::db;

use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};

/// Community → Pro upgrade for one user (SPEC-001 FR-005).
///
/// Idempotent and concurrency-safe: returns the existing membership
/// organization when present. Otherwise atomically creates the initial
/// organization owned by the user, grants the owner membership, and backfills
/// the user's Community projects into it in a single transaction.
/// No data is deleted; rollback is a new forward migration/procedure.
pub async fn ensure_initial_organization(user: &User) -> laravel::Result<Organization> {
    if let Some(membership) = OrganizationMembership::first_where(OrganizationMembership::user_id.eq(user.id)).await?
        && let Some(organization) = Organization::find(membership.organization_id).await?
    {
        return Ok(organization);
    }

    let user_id = user.id;
    let org_name = format!("{}'s Organization", user.name);
    let slug = format!("user-{user_id}");
    let owner_role = roles::OWNER.to_string();

    Box::pin(db::transaction_with_attempts(3, async move |tx| {
        if let Some(membership) = OrganizationMembership::first_where(OrganizationMembership::user_id.eq(user_id)).await?
            && let Some(organization) = Organization::find(membership.organization_id).await?
        {
            return Ok(organization);
        }

        db::query!(
            tx,
            "INSERT INTO organizations (owner_id, name, slug, created_at, updated_at) VALUES ({user_id}, {org_name}, {slug}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) ON CONFLICT (slug) DO NOTHING"
        )
        .insert()
        .await?;

        let Some(organization) = Organization::query()
            .filter(Organization::slug.eq(slug.clone()))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(500, "Failed to provision initial organization.");
        };

        let org_id = organization.id;
        db::query!(
            tx,
            "INSERT INTO organization_memberships (organization_id, user_id, role, created_at, updated_at) VALUES ({org_id}, {user_id}, {owner_role}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) ON CONFLICT (organization_id, user_id) DO NOTHING"
        )
        .insert()
        .await?;

        db::query!(
            tx,
            "UPDATE projects SET organization_id = {org_id}, updated_at = CURRENT_TIMESTAMP WHERE user_id = {user_id} AND organization_id IS NULL"
        )
        .update()
        .await?;

        Ok(organization)
    }))
    .await
}
