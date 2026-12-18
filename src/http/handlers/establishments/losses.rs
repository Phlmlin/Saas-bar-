use laravel::inertia::Page;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions::stock;
use crate::http::handlers::establishments::stock_movements;
use crate::models::{Establishment, StockMovementPolicy, User};

/// Breakage, spoilage or theft, always with its reason.
#[laravel::input]
#[validate(authorize(StockMovementPolicy::manage, route("establishment")))]
pub struct StoreLoss {
    #[validate(required.message("Choisissez un produit."))]
    pub product_id: i64,
    #[validate(
        required.message("Saisissez la quantité perdue."),
        min_value(0).message("La quantité ne peut pas être négative."),
        max_value(1_000_000).message("La quantité est trop élevée."),
        decimal(0, 2).message("La quantité a au plus deux décimales.")
    )]
    pub quantity: Decimal,
    #[validate(
        required.message("Indiquez le motif de la perte."),
        max_length(255).message("Le motif ne peut pas dépasser 255 caractères.")
    )]
    pub reason: String,
}

pub async fn create(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(StockMovementPolicy::manage, &establishment).await?;

    stock_movements::form("Stock/Loss", establishment).await
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<StoreLoss>,
) -> laravel::Result<Redirect> {
    stock::lose(&user, &establishment, input.product_id, input.quantity, input.reason).await?;

    Ok(redirect!(stock_movements::index, &establishment).with("status", "Perte enregistrée."))
}
