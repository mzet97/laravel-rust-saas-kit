use laravel::prelude::ToSpan;
use laravel::queue::{Queueable, job};
use laravel::time::Dates;

use crate::models::AuditLog;

/// Removes tenant audit entries after the fixed 365-day retention period.
#[derive(Queueable)]
pub struct PruneAuditLogs;

#[job]
impl PruneAuditLogs {
    /// Handle.
    pub async fn handle(self) -> laravel::Result<()> {
        let cutoff = laravel::now().minus(365_i32.days()).timestamp();
        AuditLog::query()
            .filter(AuditLog::created_at.lt(cutoff))
            .delete()
            .await?;

        Ok(())
    }
}
