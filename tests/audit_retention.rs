use app::actions::audit;
use app::jobs::prune_audit_logs::PruneAuditLogs;
use app::models::AuditLog;
use laravel::testing::prelude::*;
use laravel::time::Dates;

#[laravel::test]
async fn audit_retention_removes_records_older_than_365_days(app: Application) -> laravel::Result<()> {
    audit::record(None, None, "old.event", "test", None).await?;
    audit::record(None, None, "current.event", "test", None).await?;

    let logs = AuditLog::query().order_by(AuditLog::id.asc()).get().await?;
    let old_id = logs[0].id;
    let current_id = logs[1].id;
    let expired_at = laravel::now().minus(366.days()).timestamp();
    laravel::db::query!("UPDATE audit_logs SET created_at = {expired_at} WHERE id = {old_id}")
        .update()
        .await?;

    app.job(PruneAuditLogs).await.assert_succeeded();

    let remaining = AuditLog::query().get().await?;
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, current_id);

    Ok(())
}
