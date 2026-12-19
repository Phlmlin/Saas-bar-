use laravel::prelude::*;

use crate::actions::orders;
use crate::http::handlers::preparation;
use crate::models::{Destination, Order, OrderPolicy, PrepStatus, User, stations_of};

/// One tap on a card of the bar or kitchen screen. `from` is the step the card showed.
#[laravel::input]
#[validate(authorize(OrderPolicy::prepare, route("order")))]
pub struct StorePreparation {
    #[validate(required)]
    pub station: Destination,
    #[validate(required)]
    pub from: PrepStatus,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<StorePreparation>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(stations_of(&user, order.establishment_id).contains(&input.station), 403)?;

    orders::advance(&mut order, input.station, input.from).await?;

    let station = match input.station {
        Destination::Kitchen => "kitchen",
        _ => "bar",
    };

    Ok(redirect!(preparation::show, station = station))
}
