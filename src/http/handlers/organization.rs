use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Organization, OrganizationPolicy, User};

#[laravel::input(fills = Organization)]
#[validate(authenticated)]
pub struct UpdateOrganization {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub owner_name: String,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let organization = current(&user).await?;
    user.authorize(OrganizationPolicy::view, &organization).await?;

    Ok(inertia::render("Organization/Show", props! { organization }))
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<UpdateOrganization>) -> laravel::Result<Redirect> {
    let mut organization = current(&user).await?;
    user.authorize(OrganizationPolicy::update, &organization).await?;

    update!(organization { ..input }).await?;

    Ok(redirect!(show))
}

async fn current(user: &User) -> laravel::Result<Organization> {
    let Some(organization_id) = user.organization_id else {
        laravel::abort!(404);
    };

    Organization::find_or_fail(organization_id).await
}
