use laravel::prelude::*;

use crate::actions::orders;
use crate::http::handlers::pos;
use crate::models::{Order, OrderPolicy, User};

/// The guests asked for the bill.
pub async fn store(user: Authenticated<User>, order: Order) -> laravel::Result<Redirect> {
    user.authorize(OrderPolicy::update, &order).await?;

    orders::request_bill(&order).await?;

    Ok(redirect!(pos::show, order = order.id).with("status", "Addition demandée."))
}
