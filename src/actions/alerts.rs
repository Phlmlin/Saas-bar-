//! Alerts for the owner: journal entries that need their eye, pushed to the dashboard as they
//! happen. They live in `audit_logs` like the rest of the anti-theft trail.

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::audit::{self, Entry};
use crate::actions::shifts;
use crate::events::SupervisionUpdated;
use crate::models::{AuditLog, Product, User};

/// Journal actions shown to the owner as alerts.
pub const ALERTS: [&str; 5] = [
    "shift.discrepancy",
    "cancellations.repeated",
    "stock.critical",
    "pin.refused",
    "tab.limit_override",
];

/// Cancellations by one staff member during a till session that raise an alert.
pub const REPEATED_CANCELLATIONS: u64 = 3;

/// Writes an alert to the journal and refreshes the organization's dashboards.
pub async fn raise(user: &User, entry: Entry<'_>) -> laravel::Result<()> {
    let organization_id = entry.organization_id;
    audit::record(user, entry).await?;

    SupervisionUpdated { organization_id }.dispatch().await
}

/// After a cancellation: the third one by the same person since the till opened is an alert.
pub async fn watch_cancellations(user: &User, organization_id: i64, establishment_id: i64) -> laravel::Result<()> {
    let since = match shifts::open_shift_of(establishment_id).await? {
        Some(shift) => shift.opened_at,
        None => Timestamp::now().minus(12.hours()),
    };
    let cancellations = AuditLog::query()
        .filter(AuditLog::establishment_id.eq(establishment_id))
        .filter(AuditLog::user_id.eq(user.id))
        .filter(AuditLog::action.is_in(["order_item.cancelled", "order.cancelled"]))
        .filter(AuditLog::created_at.ge(since))
        .count()
        .await?;
    if cancellations != REPEATED_CANCELLATIONS {
        return Ok(());
    }

    raise(
        user,
        Entry {
            organization_id,
            establishment_id: Some(establishment_id),
            approved_by: None,
            action: "cancellations.repeated",
            entity_type: "user",
            entity_id: user.id,
            amount_xaf: None,
            before: None,
            after: None,
            reason: Some(format!(
                "{} : {cancellations} annulations depuis l'ouverture de la caisse",
                user.name
            )),
        },
    )
    .await
}

/// After a sale: a product that just reached its alert threshold is an alert. Products without a
/// threshold never raise one.
pub async fn watch_stock(user: &User, product: &Product, before: &Decimal, after: &Decimal) -> laravel::Result<()> {
    let threshold = &product.alert_threshold;
    if *threshold <= Decimal::from(0) || before <= threshold || after > threshold {
        return Ok(());
    }

    raise(
        user,
        Entry {
            organization_id: product.organization_id,
            establishment_id: Some(product.establishment_id),
            approved_by: None,
            action: "stock.critical",
            entity_type: "product",
            entity_id: product.id,
            amount_xaf: None,
            before: Some(serde_json::json!({ "stock_quantity": before })),
            after: Some(serde_json::json!({ "stock_quantity": after })),
            reason: Some(format!("{} : stock au seuil d'alerte", product.name)),
        },
    )
    .await
}
