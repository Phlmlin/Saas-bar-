use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::models::{Role, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(matches!(user.role, Role::Owner | Role::Manager), 403)?;

    Ok(inertia::render("Dashboard", ()))
}
