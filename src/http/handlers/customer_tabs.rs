pub mod repayments;

use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::current_establishment;
use crate::http::handlers::establishments::customer_tabs;
use crate::models::{CustomerTabPolicy, User};

/// The tabs of the site the user is working on. An owner looking at all of their sites is asked
/// to pick one first.
pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    Ok(match current_establishment::selected(&user, &session).await? {
        Some(establishment) => {
            user.authorize(CustomerTabPolicy::view_any, &establishment).await?;
            redirect!(customer_tabs::index, &establishment).into_response()
        }
        None if user.is_owner() => inertia::render("CustomerTabs/SelectEstablishment", props! {}).into_response(),
        None => laravel::abort!(403, "Les ardoises sont réservées à la caisse et à la direction."),
    })
}
