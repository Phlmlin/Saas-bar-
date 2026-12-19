//! Stock movements: the only way `products.stock_quantity` changes. Each function locks the
//! product row, so two movements on the same product never read the same starting quantity.

use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::validation::invalid;

use crate::actions::alerts;
use crate::models::{Establishment, Product, StockMovement, StockMovementType, User};

/// Goods received: whole cases of `pack_size` bottles plus loose units. A product sold by the
/// glass is stocked in glasses, so each bottle of its cases counts `doses_per_unit` of them.
pub async fn purchase(
    user: &User,
    establishment: &Establishment,
    product_id: i64,
    packs: i32,
    units: Decimal,
    reason: Option<String>,
) -> laravel::Result<StockMovement> {
    let mut product = locked_product(establishment, product_id, "product_id").await?;
    let per_pack = i64::from(product.pack_size) * i64::from(product.doses_per_unit);
    let quantity = Decimal::from(i64::from(packs) * per_pack) + units;
    if quantity <= Decimal::from(0) {
        invalid!(units => "Saisissez la quantité reçue.");
    }

    record(user, &mut product, StockMovementType::Purchase, quantity, reason).await
}

/// A sale from the till. Unlike a loss it may take the stock below zero: the guest is served
/// first, and the stock alert tells the manager to count.
pub async fn sell(user: &User, product_id: i64, quantity: Decimal, reason: String) -> laravel::Result<StockMovement> {
    let mut product = Product::query()
        .filter(Product::id.eq(product_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    let before = product.stock_quantity.clone();
    let after = before.clone() - quantity.clone();

    let movement = record(user, &mut product, StockMovementType::Sale, -quantity, Some(reason)).await?;
    alerts::watch_stock(user, &product, &before, &after).await?;

    Ok(movement)
}

/// A line cancelled before the bar or the kitchen started on it goes back on the shelf.
pub async fn restock(
    user: &User,
    product_id: i64,
    quantity: Decimal,
    reason: String,
) -> laravel::Result<StockMovement> {
    let mut product = Product::query()
        .filter(Product::id.eq(product_id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    record(
        user,
        &mut product,
        StockMovementType::CancellationRestock,
        quantity,
        Some(reason),
    )
    .await
}

/// Breakage, spoilage or theft. It may never take the stock below zero.
pub async fn lose(
    user: &User,
    establishment: &Establishment,
    product_id: i64,
    quantity: Decimal,
    reason: String,
) -> laravel::Result<StockMovement> {
    if quantity <= Decimal::from(0) {
        invalid!(quantity => "Saisissez la quantité perdue.");
    }
    let mut product = locked_product(establishment, product_id, "product_id").await?;
    if quantity > product.stock_quantity {
        invalid!(quantity => format!(
            "La perte dépasse le stock disponible ({}).",
            product.stock_quantity.normalized()
        ));
    }

    record(user, &mut product, StockMovementType::Loss, -quantity, Some(reason)).await
}

/// A physical count. The gap with the theoretical stock is worked out here, never by the client;
/// a count that matches records nothing.
pub async fn count(
    user: &User,
    establishment: &Establishment,
    product_id: i64,
    counted: Decimal,
    reason: &str,
    field: &str,
) -> laravel::Result<Option<StockMovement>> {
    let mut product = locked_product(establishment, product_id, field).await?;
    let gap = &counted - &product.stock_quantity;
    if gap.is_zero() {
        return Ok(None);
    }

    let movement = record(
        user,
        &mut product,
        StockMovementType::InventoryAdjustment,
        gap,
        Some(reason.to_owned()),
    )
    .await?;

    Ok(Some(movement))
}

async fn locked_product(establishment: &Establishment, product_id: i64, field: &str) -> laravel::Result<Product> {
    let product = Product::query()
        .filter(Product::id.eq(product_id))
        .filter(Product::establishment_id.eq(establishment.id))
        .lock_for_update()
        .first()
        .await?;

    match product {
        Some(product) => Ok(product),
        None => invalid!(field.to_owned() => "Choisissez un produit de cet établissement."),
    }
}

async fn record(
    user: &User,
    product: &mut Product,
    kind: StockMovementType,
    quantity_delta: Decimal,
    reason: Option<String>,
) -> laravel::Result<StockMovement> {
    let movement = create!(StockMovement {
        organization_id: product.organization_id,
        establishment_id: product.establishment_id,
        product_id: product.id,
        user_id: user.id,
        kind,
        quantity_delta: quantity_delta.clone(),
        reason,
    })
    .await?;

    update!(product { stock_quantity += quantity_delta }).await?;

    Ok(movement)
}
