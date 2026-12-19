use laravel::model::create;

use crate::models::{AuditLog, PlatformAuditLog, User};

pub async fn record_platform_action(
    admin: &User,
    organization_id: Option<i64>,
    action: &str,
    payload: serde_json::Value,
) -> laravel::Result<PlatformAuditLog> {
    create!(PlatformAuditLog {
        admin_id: admin.id,
        organization_id,
        action,
        payload,
    })
    .await
}

/// One line of the anti-theft journal, always signed by the user who acted.
pub struct Entry<'a> {
    pub organization_id: i64,
    pub establishment_id: Option<i64>,
    pub approved_by: Option<i64>,
    pub action: &'a str,
    pub entity_type: &'a str,
    pub entity_id: i64,
    pub amount_xaf: Option<i64>,
    pub before: Option<serde_json::Value>,
    pub after: Option<serde_json::Value>,
    pub reason: Option<String>,
}

pub async fn record(user: &User, entry: Entry<'_>) -> laravel::Result<AuditLog> {
    create!(AuditLog {
        organization_id: entry.organization_id,
        establishment_id: entry.establishment_id,
        user_id: user.id,
        approved_by_user_id: entry.approved_by,
        action: entry.action,
        entity_type: entry.entity_type,
        entity_id: entry.entity_id,
        amount_xaf: entry.amount_xaf,
        before_data: entry.before,
        after_data: entry.after,
        reason: entry.reason,
    })
    .await
}
