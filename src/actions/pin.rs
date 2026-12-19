//! Staff PIN codes: 4 to 6 digits, stored only as a bcrypt hash in `users.pin_hash`.

use laravel::db;
use laravel::hash::{self, Password};
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::alerts;
use crate::actions::audit::Entry;
use crate::models::User;

/// Failed approvals allowed per approver before the PIN is locked for the hour.
const APPROVAL_ATTEMPTS: Limit = Limit::per_hour(10);

/// Someone who may approve a sensitive action at this till: an owner of the organization or a
/// manager of the site, with a PIN set.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct Approver {
    pub id: i64,
    pub name: String,
    pub role: String,
}

pub async fn approvers() -> laravel::Result<Vec<Approver>> {
    db::query!("SELECT * FROM pin_approvers()").select_as().await
}

/// A manager's approval, given on the till with their PIN.
pub struct Approval {
    pub approver_id: i64,
    pub pin: Password,
}

/// Checks a manager's approval for `action`. The hash is read fresh from the database through a
/// function that only answers for this site's managers and the organization's owners: the
/// signed-in user never carries it. A wrong PIN is written to the journal, and ten in an hour
/// lock that approver's PIN until the hour is over.
pub async fn approve(user: &User, establishment_id: i64, approval: &Approval, action: &str) -> laravel::Result<i64> {
    let key = format!("pin-approval:{}", approval.approver_id);
    if let Err(throttled) = rate_limit::check(&key, APPROVAL_ATTEMPTS).await? {
        let minutes = throttled.retry_after().as_secs().div_ceil(60).max(1);
        invalid!(pin => format!("Trop d'essais pour ce code PIN. Réessayez dans {minutes} min."));
    }

    let approver_id = approval.approver_id;
    let pin_hash = db::query!("SELECT approver_pin_hash({approver_id})")
        .scalar::<Option<String>>()
        .await?
        .flatten();
    let accepted = match pin_hash {
        Some(pin_hash) => hash::check(&approval.pin, &pin_hash).await,
        None => false,
    };

    if !accepted {
        rate_limit::hit(&key, APPROVAL_ATTEMPTS).await?;
        if let Some(organization_id) = user.organization_id {
            alerts::raise(
                user,
                Entry {
                    organization_id,
                    establishment_id: Some(establishment_id),
                    approved_by: None,
                    action: "pin.refused",
                    entity_type: "user",
                    entity_id: approver_id,
                    amount_xaf: None,
                    before: None,
                    after: None,
                    reason: Some(action.to_owned()),
                },
            )
            .await?;
        }
        invalid!(pin => "Code PIN incorrect.");
    }

    rate_limit::clear(&key).await?;
    Ok(approver_id)
}

/// Whether `pin` is the PIN of the active account `user_id`, read fresh under the request's row
/// level security.
pub async fn verify(user_id: i64, pin: &str) -> laravel::Result<bool> {
    let account = User::query()
        .filter(User::id.eq(user_id))
        .filter(User::is_active.eq(true))
        .first()
        .await?;

    match account.and_then(|account| account.pin_hash) {
        Some(pin_hash) => Ok(hash::check(pin, &pin_hash).await),
        None => Ok(false),
    }
}
