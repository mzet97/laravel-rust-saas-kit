use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{Project, User};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Dashboard", props! { "name" => &user.name, projects }))
}
