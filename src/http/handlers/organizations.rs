use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::actions::audit;
use crate::http::handlers::dashboard;
use crate::models::organization::roles;
use crate::models::{Organization, OrganizationMembership, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewOrganization {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub const ACTIVE_ORGANIZATION_KEY: &str = "active_organization_id";

pub async fn switch(
    user: Authenticated<User>,
    organization: Organization,
    session: Session,
) -> laravel::Result<Redirect> {
    // Membership is the only proof accepted; foreign tenants stay hidden.
    if crate::support::tenancy::TenantContext::for_user(&user, organization.id)
        .await?
        .is_none()
    {
        laravel::abort!(404);
    }

    session.put(ACTIVE_ORGANIZATION_KEY, organization.id);

    audit::record(
        Some(user.id),
        Some(organization.id),
        "organization.switched",
        "organization",
        Some(organization.id),
    )
    .await?;

    Ok(Redirect::route(dashboard::show, ()))
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let memberships = OrganizationMembership::query()
        .filter(OrganizationMembership::user_id.eq(user.id))
        .order_by(OrganizationMembership::id.asc())
        .get()
        .await?;

    // Only organizations the user belongs to — never list other tenants.
    let organization_ids: Vec<i64> = memberships.iter().map(|m| m.organization_id).collect();
    let organizations = Organization::query()
        .filter(Organization::id.is_in(organization_ids))
        .order_by(Organization::id.asc())
        .get()
        .await?;

    let active_organization_id: Option<i64> = session.get(ACTIVE_ORGANIZATION_KEY);

    Ok(inertia::render(
        "Organizations/Index",
        props! { memberships, organizations, active_organization_id },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewOrganization>) -> laravel::Result<Redirect> {
    let slug = format!("{}-{}", input.name.slug(), laravel::str::random(6).to_lowercase());

    let organization = create!(Organization {
        name: &input.name,
        slug: slug,
        owner: &*user,
    })
    .await?;

    create!(OrganizationMembership {
        organization: &organization,
        user: &*user,
        role: roles::OWNER,
    })
    .await?;

    audit::record(
        Some(user.id),
        Some(organization.id),
        "organization.created",
        "organization",
        Some(organization.id),
    )
    .await?;

    Ok(Redirect::route(index, ()))
}
