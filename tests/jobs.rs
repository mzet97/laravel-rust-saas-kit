use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use app::jobs::prune_expired_invitations::PruneExpiredInvitations;
use app::models::{Organization, OrganizationInvitation, User};

#[laravel::test]
async fn prune_removes_only_expired_unaccepted_invitations(app: Application) -> laravel::Result<()> {
    let _ = &app;
    let owner = User::factory().create().await?;
    let organization = create!(Organization {
        name: "Prune Co",
        slug: "prune-co",
        owner: &owner,
    })
    .await?;

    let past = (laravel::now() - 1.days()).timestamp();
    let future = (laravel::now() + 1.days()).timestamp();

    let expired = create!(OrganizationInvitation {
        organization: &organization,
        email: "old@example.com",
        role: "member",
        token_hash: "expired-hash",
        expires_at: past,
    })
    .await?;

    let fresh = create!(OrganizationInvitation {
        organization: &organization,
        email: "new@example.com",
        role: "member",
        token_hash: "fresh-hash",
        expires_at: future,
    })
    .await?;

    PruneExpiredInvitations.handle().await?;

    assert!(OrganizationInvitation::find(expired.id).await?.is_none());
    assert!(OrganizationInvitation::find(fresh.id).await?.is_some());

    // Idempotent: a second run is a no-op success.
    PruneExpiredInvitations.handle().await?;

    Ok(())
}
