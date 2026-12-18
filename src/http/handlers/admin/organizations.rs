pub mod subscriptions;

use laravel::inertia::{self, Page, props};

use crate::models::Organization;

pub async fn index() -> laravel::Result<Page> {
    let organizations = Organization::query()
        .order_by(Organization::name.asc())
        .order_by(Organization::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Admin/Organizations/Index", props! { organizations }))
}
