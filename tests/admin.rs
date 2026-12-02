use laravel::testing::prelude::*;

use app::models::{AuditLog, User};

#[laravel::test]
async fn platform_admin_is_required_and_not_disclosed(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/admin").acting_as(&member).await.assert_not_found();
    app.get("/admin/audit").acting_as(&member).await.assert_not_found();

    let admin = User::factory().platform_admin().create().await?;

    app.get("/admin").acting_as(&admin).await.assert_ok();
    app.get("/admin/audit").acting_as(&admin).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn tenant_actions_leave_an_audit_trail(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    app.post("/api/v1/projects")
        .acting_as(&owner)
        .json(json!({ "name": "Audited Project" }))
        .await
        .assert_ok();

    let entries = AuditLog::query()
        .filter(AuditLog::action.eq("project.created") & AuditLog::user_id.eq(owner.id))
        .get()
        .await?;
    assert_eq!(entries.len(), 1);
    assert!(entries[0].organization_id.is_some());

    Ok(())
}
