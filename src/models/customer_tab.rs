use laravel::auth::{Access, policy};
use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Establishment, PaymentMethod, Role, User};

/// A regular customer's tab at one bar. The balance is what they owe; the server refuses any
/// charge above the credit limit unless a manager approves it with their PIN.
#[model]
pub struct CustomerTab {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub customer_name: String,
    pub phone: Option<String>,
    pub credit_limit_xaf: i64,
    #[default]
    pub current_balance_xaf: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CustomerTab {
    fn is_visible_to(&self, user: &User) -> bool {
        user.organization_id == Some(self.organization_id)
            && (user.is_owner() || user.establishment_id == Some(self.establishment_id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TabTransactionType {
    Charge,
    Repayment,
}

/// One line of a tab's history: a bill put on the tab, or money paid back. Append-only.
#[model]
pub struct TabTransaction {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub customer_tab_id: i64,
    pub order_id: Option<i64>,
    pub shift_id: Option<i64>,
    #[column("type")]
    pub kind: TabTransactionType,
    pub amount_xaf: i64,
    pub payment_method: Option<PaymentMethod>,
    pub recorded_by_user_id: i64,
    pub idempotency_key: Option<Uuid>,
    #[default]
    pub created_at: Timestamp,
}

pub struct CustomerTabPolicy;

#[policy]
impl CustomerTabPolicy {
    pub fn view_any(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if follows_tabs(user) {
            Access::allow()
        } else {
            Access::deny("Les ardoises sont réservées à la caisse et à la direction.")
        }
    }

    /// The tabs of a site are open to its managers and owners, and to the staff who cash bills.
    pub fn view(user: &User, tab: &CustomerTab) -> Access {
        if !tab.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if follows_tabs(user) {
            Access::allow()
        } else {
            Access::deny("Les ardoises sont réservées à la caisse et à la direction.")
        }
    }

    /// Opening a tab and setting its limit is a management decision.
    pub fn create(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Seuls le propriétaire et le gérant ouvrent une ardoise.")
        }
    }

    pub fn update(user: &User, tab: &CustomerTab) -> Access {
        if !tab.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if user.is_owner() || user.manages(tab.establishment_id) {
            Access::allow()
        } else {
            Access::deny("Seuls le propriétaire et le gérant modifient une ardoise.")
        }
    }

    /// Money paid back goes into the till: those who keep it record it.
    pub fn repay(user: &User, tab: &CustomerTab) -> Access {
        if !tab.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if matches!(user.role, Role::Manager | Role::Cashier)
            && user.establishment_id == Some(tab.establishment_id)
        {
            Access::allow()
        } else {
            Access::deny("Seuls la caisse et le gérant encaissent un remboursement d'ardoise.")
        }
    }
}

/// Those who put bills on tabs or run the site.
fn follows_tabs(user: &User) -> bool {
    matches!(user.role, Role::Owner | Role::Manager | Role::Cashier | Role::Server)
}
