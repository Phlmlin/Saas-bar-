use laravel::model::create;

use crate::models::{PlatformAuditLog, User};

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
