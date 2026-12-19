use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Establishment, User};

/// Where an order line is prepared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    Bar,
    Kitchen,
    None,
}

/// The units the schema names for `stock_unit`. Cases convert to bottles through `pack_size`;
/// selling a bottle by the glass comes with the point of sale.
pub const STOCK_UNITS: [&str; 3] = ["bouteille", "verre", "plat"];

#[model]
pub struct Product {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub category_id: i64,
    pub name: String,
    pub sku: Option<String>,
    pub sale_price_xaf: i64,
    #[default]
    pub cost_price_xaf: i64,
    pub destination: Destination,
    pub stock_unit: String,
    #[default]
    pub pack_size: i32,
    /// Glasses served from one bottle when the product is sold by the glass, else 1. The stock of
    /// such a product counts glasses.
    #[default]
    pub doses_per_unit: i32,
    /// Only stock movements change it, so no form writes it.
    #[default]
    pub stock_quantity: Decimal,
    #[default]
    pub alert_threshold: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
    #[belongs_to]
    pub establishment: BelongsTo<Establishment>,
}

/// Trims and upper-cases a SKU, so `" ab-12 "` and `"AB-12"` are the same code; blank means none.
pub fn normalize_sku(sku: Option<&str>) -> Option<String> {
    sku.map(str::trim).filter(|sku| !sku.is_empty()).map(str::to_uppercase)
}

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn update(user: &User, product: &Product) -> Access {
        if user.organization_id == Some(product.organization_id)
            && (user.is_owner() || user.manages(product.establishment_id))
        {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
