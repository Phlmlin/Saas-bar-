use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Establishment, User};

/// Zones offered by the form; any other zone name is allowed.
pub const SUGGESTED_ZONES: [&str; 3] = ["Salle", "Terrasse", "VIP"];

/// Set by orders once the point of sale exists; nothing else changes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TableStatus {
    Free,
    Occupied,
    BillRequested,
}

/// A table of the floor plan.
#[model]
pub struct Table {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub name: String,
    pub zone: String,
    pub capacity: Option<i32>,
    #[default]
    pub status: TableStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub establishment: BelongsTo<Establishment>,
}

impl Table {
    fn is_visible_to(&self, user: &User) -> bool {
        user.organization_id == Some(self.organization_id)
            && (user.is_owner() || user.establishment_id == Some(self.establishment_id))
    }
}

pub struct TablePolicy;

#[policy]
impl TablePolicy {
    /// The owner lays out every site, a manager their own; floor staff only look at the plan.
    pub fn create(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas modifier le plan de salle de cet établissement.")
        }
    }

    pub fn update(user: &User, table: &Table) -> Access {
        if !table.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if user.is_owner() || user.manages(table.establishment_id) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas modifier le plan de salle de cet établissement.")
        }
    }

    pub fn delete(user: &User, table: &Table) -> Access {
        Self::update(user, table)
    }
}
