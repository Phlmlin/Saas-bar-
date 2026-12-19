use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::establishments::tables;
use crate::models::{Establishment, Role, User};

/// The floor space belongs to a site, so only staff attached to one may open it. Those who serve
/// guests get the floor plan; the bar and the kitchen keep their own screen.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(user.role.is_local(), 403)?;

    let serves_guests = matches!(user.role, Role::Manager | Role::Cashier | Role::Server);
    let floor_plan = match (serves_guests, user.establishment_id) {
        (true, Some(establishment_id)) => {
            let establishment = Establishment::find_or_fail(establishment_id).await?;
            Some(tables::tables_of(&establishment).await?)
        }
        _ => None,
    };

    Ok(inertia::render("Terrain/Home", props! { "tables" => floor_plan }))
}
