use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Organization, User};

#[model(table = "organization_memberships")]
pub struct OrganizationMembership {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: i64,
    #[default]
    pub role: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(OrganizationMembership)]
pub struct OrganizationMembershipFactory;

impl OrganizationMembershipFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<OrganizationMembership> {
        create!(OrganizationMembership {
            role: "member",
            organization: Organization::factory(),
            user: User::factory(),
        })
    }
}
