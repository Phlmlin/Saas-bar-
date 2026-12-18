//! The context that row level security reads (`docs/architecture/multi-tenant.md`).
//!
//! `set_config(.., true)` only lasts until the end of the current transaction, so a pooled
//! connection never carries one request's tenant into the next. Every call writes all the
//! variables, so a context never inherits a value from an earlier one either.

use laravel::db;

use crate::models::User;

/// Posts `user`'s tenant for the rest of the current transaction; `None` is a guest, who sees no
/// tenant row. A super admin gets no organization: only [`enter_platform_scope`] opens theirs.
pub async fn set_context(user: Option<&User>) -> laravel::Result<()> {
    let user = user.filter(|user| user.is_active);
    let user_id = setting(user.map(|user| user.id));
    let organization_id = setting(user.and_then(|user| user.organization_id));
    let establishment_id = setting(
        user.filter(|user| user.role.is_local())
            .and_then(|user| user.establishment_id),
    );

    db::query!(
        "SELECT set_config('app.user_id', {user_id}, true),
            set_config('app.organization_id', {organization_id}, true),
            set_config('app.establishment_id', {establishment_id}, true),
            set_config('app.scope', '', true)"
    )
    .select()
    .await?;

    Ok(())
}

/// Opens every tenant to the current user for the rest of the transaction. The database grants
/// it only when `app.user_id` is an active super admin, and every platform write names them.
pub async fn enter_platform_scope() -> laravel::Result<()> {
    db::query!("SELECT set_config('app.scope', 'platform', true)")
        .select()
        .await?;

    Ok(())
}

/// Runs `work` in a transaction as `user`, for jobs and commands that run outside a request.
pub async fn as_user<T>(user: &User, work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    db::transaction(async |_| {
        set_context(Some(user)).await?;
        work().await
    })
    .await
}

fn setting(value: Option<i64>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}
