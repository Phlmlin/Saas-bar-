use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::current_establishment;
use crate::http::handlers::establishments::stock_movements;
use crate::models::{Role, User};

/// The stock of the site the user is working on. An owner looking at all of their sites is asked
/// to pick one first.
pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    laravel::abort_unless(user.is_owner() || user.role == Role::Manager, 403)?;

    Ok(match current_establishment::selected(&user, &session).await? {
        Some(establishment) => redirect!(stock_movements::index, &establishment).into_response(),
        None => inertia::render("Stock/SelectEstablishment", props! {}).into_response(),
    })
}
