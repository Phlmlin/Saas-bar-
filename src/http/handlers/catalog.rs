use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::current_establishment;
use crate::http::handlers::establishments::products;
use crate::models::{Establishment, Role, User};

/// The catalog of the site the user is working on. An owner looking at all of their sites is
/// asked to pick one first.
pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    laravel::abort_unless(user.is_owner() || user.role == Role::Manager, 403)?;

    let selected = if user.is_owner() {
        session.get::<i64>(current_establishment::SESSION_KEY)
    } else {
        user.establishment_id
    };
    let establishment = match selected {
        Some(id) => Establishment::find(id).await?.filter(|site| site.is_visible_to(&user)),
        None => None,
    };

    Ok(match establishment {
        Some(establishment) => redirect!(products::index, &establishment).into_response(),
        None => inertia::render("Catalog/SelectEstablishment", props! {}).into_response(),
    })
}
