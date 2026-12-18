use laravel::inertia::Page;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions::stock;
use crate::http::handlers::establishments::stock_movements;
use crate::models::{Establishment, StockMovementPolicy, User};

/// Goods received, counted in cases of the product's `pack_size` and loose units.
#[laravel::input]
#[validate(authorize(StockMovementPolicy::manage, route("establishment")))]
pub struct StorePurchase {
    #[validate(required.message("Choisissez un produit."))]
    pub product_id: i64,
    #[validate(
        min_value(0).message("Le nombre de casiers ne peut pas être négatif."),
        max_value(10_000).message("Le nombre de casiers est trop élevé.")
    )]
    pub packs: Option<i32>,
    #[validate(
        min_value(0).message("La quantité ne peut pas être négative."),
        max_value(1_000_000).message("La quantité est trop élevée."),
        decimal(0, 2).message("La quantité a au plus deux décimales.")
    )]
    pub units: Option<Decimal>,
    #[validate(max_length(255).message("La note ne peut pas dépasser 255 caractères."))]
    pub reason: Option<String>,
}

pub async fn create(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(StockMovementPolicy::manage, &establishment).await?;

    stock_movements::form("Stock/Purchase", establishment).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<StorePurchase>,
) -> laravel::Result<Redirect> {
    stock::purchase(
        &user,
        &establishment,
        input.product_id,
        input.packs.unwrap_or_default(),
        input.units.unwrap_or_default(),
        input.reason,
    )
    .await?;

    Ok(redirect!(stock_movements::index, &establishment).with("status", "Entrée de stock enregistrée."))
}
