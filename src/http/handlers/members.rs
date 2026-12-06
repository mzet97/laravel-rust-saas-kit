use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::audit;
use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};
use crate::support::authorization::Permission;
use crate::support::tenancy::TenantContext;

#[laravel::input]
#[validate(authenticated)]
/// Change role.
pub struct ChangeRole {
    #[validate(required)]
    /// Role within the organization (owner/admin/billing/member/viewer).
    pub role: String,
}

#[laravel::input]
#[validate(authenticated)]
/// Transfer ownership.
pub struct TransferOwnership {
    /// User this record belongs to.
    pub user_id: i64,
}

async fn tenant(user: &User, request: &Request, organization: &Organization) -> laravel::Result<TenantContext> {
    TenantContext::for_api_organization(user, request, organization.id).await
}

fn check_membership_org(membership: &OrganizationMembership, organization: &Organization) -> laravel::Result<()> {
    if membership.organization_id != organization.id {
        laravel::abort!(404);
    }

    Ok(())
}

/// An organization must never be left without a valid owner: locks all owner
/// rows inside the active transaction before verifying the last-owner invariant.
async fn guard_not_last_owner_locked(organization_id: i64, membership: &OrganizationMembership) -> laravel::Result<()> {
    if membership.role == roles::OWNER {
        let owners = OrganizationMembership::query()
            .filter(
                OrganizationMembership::organization_id.eq(organization_id)
                    & OrganizationMembership::role.eq(roles::OWNER),
            )
            .order_by(OrganizationMembership::id.asc())
            .lock_for_update()
            .get()
            .await?;
        if owners.len() <= 1 {
            laravel::abort!(422, "Transfer ownership before changing the last owner.");
        }
    }

    Ok(())
}

/// Change role.
pub async fn change_role(
    user: Authenticated<User>,
    organization: Organization,
    membership: OrganizationMembership,
    form: laravel::validation::ValidRequest<ChangeRole>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = form.into_parts();
    let tenant = tenant(&user, &request, &organization).await?;
    if !tenant.can_permission(Permission::MembersManage) {
        laravel::abort!(403, "Your role cannot manage members.");
    }
    check_membership_org(&membership, &organization)?;

    if input.role == roles::OWNER {
        laravel::abort!(422, "Use ownership transfer to appoint a new owner.");
    }
    if !matches!(input.role.as_str(), "admin" | "billing" | "member" | "viewer") {
        laravel::abort!(422, "Invalid role.");
    }

    let organization_id = organization.id;
    let membership_id = membership.id;
    let actor_id = user.id;
    let next_role = input.role.clone();

    db::transaction_with_attempts(3, async move |_| {
        let _locked_org = Organization::query()
            .filter(Organization::id.eq(organization_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(mut locked_membership) = OrganizationMembership::query()
            .filter(
                OrganizationMembership::id.eq(membership_id)
                    & OrganizationMembership::organization_id.eq(organization_id),
            )
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        guard_not_last_owner_locked(organization_id, &locked_membership).await?;

        update!(locked_membership { role: &next_role }).await?;

        audit::record(
            Some(actor_id),
            Some(organization_id),
            "member.role_changed",
            "organization_membership",
            Some(membership_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Json(json!({ "id": membership_id, "role": input.role })))
}

/// Remove.
pub async fn remove(
    user: Authenticated<User>,
    organization: Organization,
    membership: OrganizationMembership,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let tenant = tenant(&user, &request, &organization).await?;
    let is_self = membership.user_id == user.id;
    if !tenant.can_permission(Permission::MembersManage) && !is_self {
        laravel::abort!(403, "Your role cannot manage members.");
    }
    check_membership_org(&membership, &organization)?;

    let organization_id = organization.id;
    let membership_id = membership.id;
    let actor_id = user.id;

    db::transaction_with_attempts(3, async move |_| {
        let _locked_org = Organization::query()
            .filter(Organization::id.eq(organization_id))
            .lock_for_update()
            .first()
            .await?;

        let Some(locked_membership) = OrganizationMembership::query()
            .filter(
                OrganizationMembership::id.eq(membership_id)
                    & OrganizationMembership::organization_id.eq(organization_id),
            )
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        guard_not_last_owner_locked(organization_id, &locked_membership).await?;

        locked_membership.delete().await?;

        audit::record(
            Some(actor_id),
            Some(organization_id),
            "member.removed",
            "organization_membership",
            Some(membership_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Json(json!({ "removed": membership_id })))
}

/// Transfer ownership.
pub async fn transfer_ownership(
    user: Authenticated<User>,
    organization: Organization,
    form: laravel::validation::ValidRequest<TransferOwnership>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = form.into_parts();
    let tenant = tenant(&user, &request, &organization).await?;
    if tenant.role != roles::OWNER {
        laravel::abort!(403, "Only the current owner can transfer ownership.");
    }

    if input.user_id == user.id {
        laravel::abort!(422, "You already own this organization.");
    }

    let organization_id = organization.id;
    let actor_id = user.id;
    let target_user_id = input.user_id;

    // Atomically lock the organization row and memberships in deterministic
    // order so ownership transfer can never split or leave zero owners.
    db::transaction_with_attempts(3, async move |_| {
        let Some(mut locked_org) = Organization::query()
            .filter(Organization::id.eq(organization_id))
            .lock_for_update()
            .first()
            .await?
        else {
            laravel::abort!(404);
        };

        let memberships = OrganizationMembership::query()
            .filter(OrganizationMembership::organization_id.eq(organization_id))
            .order_by(OrganizationMembership::id.asc())
            .lock_for_update()
            .get()
            .await?;

        let Some(mut current) = memberships.iter().find(|m| m.user_id == actor_id).cloned() else {
            laravel::abort!(403, "Only the current owner can transfer ownership.");
        };

        if current.role != roles::OWNER {
            laravel::abort!(403, "Only the current owner can transfer ownership.");
        }

        let Some(mut target) = memberships.into_iter().find(|m| m.user_id == target_user_id) else {
            laravel::abort!(422, "The new owner must be a member of the organization.");
        };

        update!(target { role: roles::OWNER }).await?;
        update!(current { role: roles::ADMIN }).await?;
        update!(locked_org {
            owner_id: target_user_id
        })
        .await?;

        audit::record(
            Some(actor_id),
            Some(organization_id),
            "organization.ownership_transferred",
            "organization",
            Some(organization_id),
        )
        .await?;

        Ok(())
    })
    .await?;

    Ok(Json(json!({
        "organization_id": organization_id,
        "owner_id": input.user_id,
    })))
}
