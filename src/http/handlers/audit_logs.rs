use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{AuditLog, AuditLogPolicy, Establishment, User};

/// Filters of the journal: one site, or every site of the organization for the owner.
#[laravel::query]
pub struct JournalFilter {
    pub establishment: Option<i64>,
}

#[derive(Serialize)]
struct JournalEntry {
    id: i64,
    establishment: Option<String>,
    user: Option<String>,
    approved_by: Option<String>,
    action: String,
    amount_xaf: Option<i64>,
    reason: Option<String>,
    created_at: Timestamp,
}

const PAGE_SIZE: u64 = 200;

/// The anti-theft journal: cancellations, discounts, deleted tickets, till gaps and refused PINs,
/// newest first. Read-only, like the table behind it.
pub async fn index(user: Authenticated<User>, Query(filter): Query<JournalFilter>) -> laravel::Result<Page> {
    user.authorize(AuditLogPolicy::view_any, ()).await?;

    let sites = Establishment::query()
        .filter(Establishment::visible_to(&user))
        .order_by(Establishment::name.asc())
        .get()
        .await?;
    let site = filter
        .establishment
        .filter(|id| sites.iter().any(|site| site.id == *id))
        .or(user.establishment_id);

    let mut query = AuditLog::query()
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc());
    if let Some(site) = site {
        query = query.filter(AuditLog::establishment_id.eq(site));
    }
    let logs = query.limit(PAGE_SIZE).get().await?;

    let user_ids: Vec<i64> = logs
        .iter()
        .flat_map(|log| [Some(log.user_id), log.approved_by_user_id])
        .flatten()
        .collect();
    let names: HashMap<i64, String> = User::query()
        .filter(User::id.is_in(user_ids))
        .get()
        .await?
        .into_iter()
        .map(|member| (member.id, member.name))
        .collect();
    let site_names: HashMap<i64, String> = sites.iter().map(|site| (site.id, site.name.clone())).collect();

    let entries: Vec<JournalEntry> = logs
        .into_iter()
        .map(|log| JournalEntry {
            id: log.id,
            establishment: log.establishment_id.and_then(|id| site_names.get(&id).cloned()),
            user: names.get(&log.user_id).cloned(),
            approved_by: log.approved_by_user_id.and_then(|id| names.get(&id).cloned()),
            action: log.action,
            amount_xaf: log.amount_xaf,
            reason: log.reason,
            created_at: log.created_at,
        })
        .collect();

    Ok(inertia::render(
        "AuditLogs/Index",
        props! {
            entries,
            "establishments" => sites,
            "selected_establishment_id" => site,
        },
    ))
}
