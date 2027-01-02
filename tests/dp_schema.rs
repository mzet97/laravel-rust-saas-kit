#![cfg(feature = "developer-platform")]
use app::actions::{data_export, tenancy};
use app::models::developer::{AppBranch, DeveloperAccount};
use app::models::{OrganizationMembership, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_is_scoped_exportable_and_erased_with_the_account(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let org = tenancy::ensure_initial_organization(&owner).await?;
    create!(DeveloperAccount {
        user_id: owner.id,
        organization_id: org.id
    })
    .await?;
    create!(AppBranch {
        organization_id: org.id,
        name: "headquarters"
    })
    .await?;
    let export = data_export::collect(&owner).await?;
    assert_eq!(export["developer_accounts"][0]["organization_id"], org.id);
    assert!(!export.to_string().contains("secret_hash"));
    let colleague = User::factory().create().await?;
    let other = tenancy::ensure_initial_organization(&colleague).await?;
    let membership = create!(OrganizationMembership {
        user_id: owner.id,
        organization_id: other.id,
        role: "admin"
    })
    .await?;
    create!(DeveloperAccount {
        user_id: owner.id,
        organization_id: other.id
    })
    .await?;
    let joined = data_export::collect(&owner).await?;
    assert_eq!(joined["developer_accounts"].as_array().unwrap().len(), 2);
    membership.delete().await?;
    let left = data_export::collect(&owner).await?;
    assert_eq!(left["developer_accounts"], export["developer_accounts"]);
    User::query().filter(User::id.eq(owner.id)).delete().await?;
    app.assert_database_missing("developer_accounts", json!({"user_id":owner.id}))
        .await;
    Ok(())
}
