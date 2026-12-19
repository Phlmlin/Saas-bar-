use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Establishment, Role, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShiftStatus {
    Open,
    Closed,
}

/// A till session. The counted and expected amounts stay empty until the blind closing, and a
/// database trigger keeps a closed shift as it was closed.
#[model]
pub struct Shift {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub user_id: i64,
    #[default]
    pub status: ShiftStatus,
    pub opening_float_xaf: i64,
    pub declared_cash_xaf: Option<i64>,
    pub declared_mobile_money_xaf: Option<i64>,
    pub declared_card_xaf: Option<i64>,
    pub expected_cash_xaf: Option<i64>,
    pub expected_mobile_money_xaf: Option<i64>,
    pub expected_card_xaf: Option<i64>,
    pub discrepancy_xaf: Option<i64>,
    pub closing_note: Option<String>,
    #[default]
    pub opened_at: Timestamp,
    pub closed_at: Option<Timestamp>,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Shift {
    pub fn is_open(&self) -> bool {
        self.status == ShiftStatus::Open
    }

    fn is_visible_to(&self, user: &User) -> bool {
        user.organization_id == Some(self.organization_id)
            && (user.is_owner() || user.establishment_id == Some(self.establishment_id))
    }
}

/// Who holds the till of a site: its cashiers and its manager.
fn keeps_till(user: &User, establishment_id: i64) -> bool {
    matches!(user.role, Role::Cashier | Role::Manager) && user.establishment_id == Some(establishment_id)
}

pub struct ShiftPolicy;

#[policy]
impl ShiftPolicy {
    /// The owner and the manager review the closings of a site; the floor staff don't.
    pub fn view_any(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas consulter les clôtures de cet établissement.")
        }
    }

    /// A closed till's recap shows what was expected, so a cashier sees only the tills they
    /// opened; an open one only leads to its blind count.
    pub fn view(user: &User, shift: &Shift) -> Access {
        if !shift.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if user.is_owner()
            || user.manages(shift.establishment_id)
            || (keeps_till(user, shift.establishment_id) && (shift.is_open() || shift.user_id == user.id))
        {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas consulter cette caisse.")
        }
    }

    pub fn open(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if keeps_till(user, establishment.id) {
            Access::allow()
        } else {
            Access::deny("Seuls le caissier et le gérant de l'établissement ouvrent la caisse.")
        }
    }

    pub fn close(user: &User, shift: &Shift) -> Access {
        if !shift.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if keeps_till(user, shift.establishment_id) {
            Access::allow()
        } else {
            Access::deny("Seuls le caissier et le gérant de l'établissement clôturent la caisse.")
        }
    }
}
