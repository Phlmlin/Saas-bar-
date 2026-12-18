//! Staff PIN codes: 4 to 6 digits, stored only as a bcrypt hash in `users.pin_hash`.

use laravel::hash;

use crate::models::User;

/// Whether `pin` is the PIN of the active account `user_id`. The hash is always read fresh from
/// the database, under the request's row level security: the signed-in user never carries it.
///
/// TODO: when a route uses this (manager approval, user switch), rate-limit attempts per account
/// and record failed attempts in `audit_logs`.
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
