use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::models::User;

/// The floor space belongs to a site, so only staff attached to one may open it.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(user.role.is_local(), 403)?;

    Ok(inertia::render("Terrain/Home", ()))
}
