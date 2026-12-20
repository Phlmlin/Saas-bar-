use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Organization, PlatformAuditLog, User};

const PAGE_SIZE: u64 = 200;

#[derive(Serialize)]
struct PlatformAuditEntry {
    id: i64,
    admin: Option<String>,
    organization: Option<String>,
    action: String,
    payload: serde_json::Value,
    created_at: Timestamp,
}

/// Append-only platform journal, read-only: no update or delete route exists.
pub async fn index() -> laravel::Result<Page> {
    let logs = PlatformAuditLog::query()
        .order_by(PlatformAuditLog::created_at.desc())
        .order_by(PlatformAuditLog::id.desc())
        .limit(PAGE_SIZE)
        .get()
        .await?;

    let admin_ids: Vec<i64> = logs.iter().map(|log| log.admin_id).collect();
    let organization_ids: Vec<i64> = logs.iter().filter_map(|log| log.organization_id).collect();

    let admins: HashMap<i64, String> = if admin_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(admin_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect()
    };

    let organizations: HashMap<i64, String> = if organization_ids.is_empty() {
        HashMap::new()
    } else {
        Organization::query()
            .filter(Organization::id.is_in(organization_ids))
            .get()
            .await?
            .into_iter()
            .map(|organization| (organization.id, organization.name))
            .collect()
    };

    let entries: Vec<PlatformAuditEntry> = logs
        .into_iter()
        .map(|log| PlatformAuditEntry {
            id: log.id,
            admin: admins.get(&log.admin_id).cloned(),
            organization: log.organization_id.and_then(|id| organizations.get(&id).cloned()),
            action: log.action,
            payload: log.payload,
            created_at: log.created_at,
        })
        .collect();

    Ok(inertia::render("Admin/AuditLogs/Index", props! { entries }))
}
