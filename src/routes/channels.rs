use laravel::auth::Authenticated;
use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Organization, User};
use crate::support::tenancy::TenantContext;

pub fn routes(channel: &mut Channels) {
    // Private per-organization channel: members only (SPEC-020).
    channel.private("organizations.{organization}", organization_channel);
    // Private per-user channel: self only.
    channel.private("users.{target}", user_channel);
}

async fn organization_channel(organization: Organization, user: Authenticated<User>) -> bool {
    TenantContext::for_user(&user, organization.id)
        .await
        .map(|context| context.is_some())
        .unwrap_or(false)
}

async fn user_channel(Params(target): Params<i64>, user: Authenticated<User>) -> bool {
    target == user.id
}
