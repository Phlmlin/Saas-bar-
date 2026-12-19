use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::orders::{self, Line};
use crate::http::handlers::pos;
use crate::models::{Establishment, OrderPolicy, User};

#[laravel::input]
pub struct OrderLine {
    #[validate(required.message("Choisissez un article."))]
    pub product_id: i64,
    #[validate(
        required.message("Indiquez la quantité."),
        min_value(1).message("La quantité est au moins de 1."),
        max_value(100).message("La quantité est au plus de 100."),
        invalid = "La quantité est un nombre entier."
    )]
    pub quantity: i32,
}

impl From<OrderLine> for Line {
    fn from(line: OrderLine) -> Self {
        Line {
            product_id: line.product_id,
            quantity: line.quantity,
        }
    }
}

/// A new bill with its first round. The till generates `offline_client_id` once per bill and
/// sends it again unchanged on any retry.
#[laravel::input]
#[validate(authorize(OrderPolicy::create, route("establishment")))]
pub struct StoreOrder {
    #[validate(
        required.message("Le ticket n'a pas d'identifiant : rechargez la caisse."),
        invalid = "L'identifiant du ticket est invalide : rechargez la caisse."
    )]
    pub offline_client_id: Uuid,
    pub table_id: Option<i64>,
    #[validate(
        required.message("Ajoutez au moins un article."),
        max_items(50).message("Une tournée compte au plus 50 lignes.")
    )]
    pub lines: Vec<OrderLine>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<StoreOrder>,
) -> laravel::Result<Redirect> {
    let order = orders::open(
        &user,
        &establishment,
        input.offline_client_id,
        input.table_id,
        input.lines.into_iter().map(Line::from).collect(),
    )
    .await?;

    Ok(redirect!(pos::show, order = order.id).with("status", format!("Commande n° {} envoyée.", order.order_number)))
}
