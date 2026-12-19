use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Destination, Establishment, Product, Role, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Open,
    Sent,
    Ready,
    Served,
    Paid,
    Cancelled,
}

impl OrderStatus {
    /// Still on the bill: new rounds can be added and it waits to be paid.
    pub fn is_unpaid(self) -> bool {
        !matches!(self, OrderStatus::Paid | OrderStatus::Cancelled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PrepStatus {
    Pending,
    Preparing,
    Ready,
    Served,
    Cancelled,
}

/// A bill, at a table or at the counter. Its amounts are worked out by the server from the
/// prices of the catalog, never taken from the till screen.
#[model]
pub struct Order {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub shift_id: i64,
    pub table_id: Option<i64>,
    pub server_id: i64,
    pub order_number: String,
    #[default]
    pub status: OrderStatus,
    #[default]
    pub subtotal_xaf: i64,
    #[default]
    pub discount_xaf: i64,
    #[default]
    pub total_xaf: i64,
    pub offline_client_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub items: HasMany<OrderItem>,
}

/// One line of a bill, priced when it was ordered.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub order_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price_xaf: i64,
    pub total_xaf: i64,
    #[default]
    pub prep_status: PrepStatus,
    pub cancelled_by_user_id: Option<i64>,
    pub approved_by_manager_id: Option<i64>,
    pub cancellation_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub product: BelongsTo<Product>,
}

/// Who takes orders and cashes them: the floor staff of the site and its manager.
pub fn serves_guests(user: &User, establishment_id: i64) -> bool {
    matches!(user.role, Role::Manager | Role::Cashier | Role::Server) && user.establishment_id == Some(establishment_id)
}

/// The stations a staff member prepares at: the bar staff the bar, the kitchen staff the kitchen,
/// and the manager both.
pub fn stations_of(user: &User, establishment_id: i64) -> Vec<Destination> {
    if user.establishment_id != Some(establishment_id) {
        return Vec::new();
    }

    match user.role {
        Role::Manager => vec![Destination::Bar, Destination::Kitchen],
        Role::Bar => vec![Destination::Bar],
        Role::Kitchen => vec![Destination::Kitchen],
        _ => Vec::new(),
    }
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn create(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if serves_guests(user, establishment.id) {
            Access::allow()
        } else {
            Access::deny("Seuls le personnel de salle, la caisse et le gérant prennent les commandes.")
        }
    }

    pub fn update(user: &User, order: &Order) -> Access {
        if user.organization_id != Some(order.organization_id)
            || !(user.is_owner() || user.establishment_id == Some(order.establishment_id))
        {
            Access::deny_as_not_found()
        } else if serves_guests(user, order.establishment_id) {
            Access::allow()
        } else {
            Access::deny("Seuls le personnel de salle, la caisse et le gérant traitent les commandes.")
        }
    }

    pub fn prepare(user: &User, order: &Order) -> Access {
        if user.organization_id != Some(order.organization_id)
            || !(user.is_owner() || user.establishment_id == Some(order.establishment_id))
        {
            Access::deny_as_not_found()
        } else if stations_of(user, order.establishment_id).is_empty() {
            Access::deny("Seuls le bar, la cuisine et le gérant font avancer la préparation.")
        } else {
            Access::allow()
        }
    }
}
