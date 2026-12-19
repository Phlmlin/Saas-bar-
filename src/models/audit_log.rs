use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{Role, User};

/// The anti-theft journal. Append-only: a database trigger rejects every update and delete, and
/// the runtime role may only add rows signed with its own user.
#[model]
pub struct AuditLog {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: Option<i64>,
    pub user_id: i64,
    pub approved_by_user_id: Option<i64>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: i64,
    pub amount_xaf: Option<i64>,
    pub before_data: Option<serde_json::Value>,
    pub after_data: Option<serde_json::Value>,
    pub reason: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

pub struct AuditLogPolicy;

#[policy]
impl AuditLogPolicy {
    /// The owner reads the journal of every site, a manager the one of their own site.
    pub fn view_any(user: &User) -> bool {
        matches!(user.role, Role::Owner | Role::Manager) && user.organization_id.is_some()
    }
}
