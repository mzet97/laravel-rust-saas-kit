mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(prune_expired_invitations).daily();
}

async fn prune_expired_invitations() -> laravel::Result<()> {
    crate::jobs::prune_expired_invitations::PruneExpiredInvitations
        .dispatch()
        .await?;

    Ok(())
}
