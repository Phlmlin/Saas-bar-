use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::{admin, dashboard, preparation, session, terrain};
use crate::models::{Role, User};

/// Sends each account to its own space: the platform admin, the owner's and manager's
/// supervision, or the floor screens for the rest of the staff.
#[laravel::auth::page(home)]
pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        return Ok(redirect!(session::create));
    };

    Ok(match user.role {
        Role::SuperAdmin => redirect!(admin::dashboard::show),
        Role::Owner | Role::Manager => redirect!(dashboard::show),
        Role::Cashier | Role::Server => redirect!(terrain::show),
        Role::Bar | Role::Kitchen => redirect!(preparation::show),
    })
}
