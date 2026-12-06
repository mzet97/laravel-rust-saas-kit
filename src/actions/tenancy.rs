use laravel::db;
use laravel::model::create;

use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};

/// Community → Pro upgrade for one user (SPEC-001 FR-005).
///
/// Idempotent and concurrency-safe: returns the existing membership
/// organization when present. Otherwise locks the user row inside a single
/// transaction, verifies ownership before ever reusing `user-{id}` (so a
/// transferred-and-left organization can never be reclaimed), provisions a
/// distinct organization when needed, grants owner membership, and backfills
/// the user's Community projects.
/// No data is deleted; rollback is a new forward migration/procedure.
pub async fn ensure_initial_organization(user: &User) -> laravel::Result<Organization> {
    if let Some(membership) = OrganizationMembership::first_where(OrganizationMembership::user_id.eq(user.id)).await?
        && let Some(organization) = Organization::find(membership.organization_id).await?
    {
        return Ok(organization);
    }

    let user_id = user.id;
    let org_name = format!("{}'s Organization", user.name);
    let base_slug = format!("user-{user_id}");
    let owner_role = roles::OWNER.to_string();

    Box::pin(db::transaction_with_attempts(3, async move |tx| {
        // Serialize initial-organization provisioning per user.
        let _locked_user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;

        if let Some(membership) = OrganizationMembership::first_where(OrganizationMembership::user_id.eq(user_id)).await?
            && let Some(organization) = Organization::find(membership.organization_id).await?
        {
            return Ok(organization);
        }

        // Reuse `user-{id}` ONLY if it already exists AND is still owned by
        // this user; if ownership was transferred, provision a fresh slug.
        let organization = match Organization::query()
            .filter(Organization::slug.eq(base_slug.clone()))
            .lock_for_update()
            .first()
            .await?
        {
            Some(existing) if existing.owner_id == user_id => existing,
            Some(_) => {
                let fresh_slug = format!("{base_slug}-{}", laravel::str::random(6).to_lowercase());
                create!(Organization {
                    owner_id: user_id,
                    name: org_name.clone(),
                    slug: fresh_slug,
                })
                .await?
            }
            None => {
                create!(Organization {
                    owner_id: user_id,
                    name: org_name.clone(),
                    slug: base_slug.clone(),
                })
                .await?
            }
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
