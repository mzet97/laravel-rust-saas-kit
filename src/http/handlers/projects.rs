use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Project, User};

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct NewProject {
    #[validate(required, max_length(255))]
    pub name: String,
    pub description: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(inertia::render("Projects/Index", props! { projects }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Redirect> {
    create!(Project {
        user: &*user,
        status: "active",
        ..input
    })
    .await?;

    Ok(Redirect::route(index, ()))
}

pub async fn destroy(user: Authenticated<User>, project: Project) -> laravel::Result<Redirect> {
    if project.user_id != user.id {
        laravel::abort!(404);
    }

    let project = project;
    project.delete().await?;

    Ok(Redirect::route(index, ()))
}

pub async fn api_index(user: Authenticated<User>) -> laravel::Result<Json<Vec<Project>>> {
    let projects = Project::query()
        .filter(Project::user_id.eq(user.id))
        .order_by(Project::id.desc())
        .get()
        .await?;

    Ok(Json(projects))
}

pub async fn api_store(user: Authenticated<User>, Valid(input): Valid<NewProject>) -> laravel::Result<Json<Project>> {
    let project = create!(Project {
        user: &*user,
        status: "active",
        ..input
    })
    .await?;

    Ok(Json(project))
}
