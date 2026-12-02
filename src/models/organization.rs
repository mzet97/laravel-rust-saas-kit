use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{OrganizationMembership, User};

pub mod roles {
    pub const OWNER: &str = "owner";
    pub const ADMIN: &str = "admin";
    pub const BILLING: &str = "billing";
    pub const MEMBER: &str = "member";
    pub const VIEWER: &str = "viewer";
}

#[model]
pub struct Organization {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub slug: String,
    pub deletion_requested_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub memberships: HasMany<OrganizationMembership>,
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.name(),
            slug: fake.unique().slug(),
            owner: User::factory(),
        })
    }
}
