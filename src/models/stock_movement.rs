use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Establishment, Product, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StockMovementType {
    Purchase,
    Sale,
    Loss,
    InventoryAdjustment,
    CancellationRestock,
}

/// Append-only: a database trigger rejects every update and delete. The product's
/// `stock_quantity` is the running sum of its movements.
#[model]
pub struct StockMovement {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub product_id: i64,
    pub user_id: i64,
    #[column("type")]
    #[serde(rename = "type")]
    pub kind: StockMovementType,
    pub quantity_delta: Decimal,
    pub reason: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

pub struct StockMovementPolicy;

#[policy]
impl StockMovementPolicy {
    /// The owner keeps the stock of every site, a manager the stock of their own; field staff see
    /// their site but don't manage it.
    pub fn manage(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas gérer le stock de cet établissement.")
        }
    }
}
