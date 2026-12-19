use laravel::prelude::*;

use crate::actions::orders::{self, Line};
use crate::http::handlers::establishments::orders::OrderLine;
use crate::http::handlers::pos;
use crate::models::{Order, OrderPolicy, User};

/// Another round on a running bill.
#[laravel::input]
#[validate(authorize(OrderPolicy::update, route("order")))]
pub struct StoreRound {
    /// How many lines the till showed, so a repeated tap is refused instead of sold twice.
    #[validate(required)]
    pub known_items: u64,
    #[validate(
        required.message("Ajoutez au moins un article."),
        max_items(50).message("Une tournée compte au plus 50 lignes.")
    )]
    pub lines: Vec<OrderLine>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<StoreRound>,
) -> laravel::Result<Redirect> {
    orders::add_round(
        &user,
        &mut order,
        input.known_items,
        input.lines.into_iter().map(Line::from).collect(),
    )
    .await?;

    Ok(redirect!(pos::show, order = order.id).with(
        "status",
        format!("Tournée envoyée sur la commande n° {}.", order.order_number),
    ))
}
