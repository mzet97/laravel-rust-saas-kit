use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Project {
    pub id: i64,
    pub user_id: i64,
    pub organization_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            name: fake.name(),
            status: "active",
            user: User::factory(),
        })
    }
}
