use laravel::model::model;
use laravel::time::Timestamp;

/// Append-only: a database trigger rejects every update and delete.
#[model]
pub struct PlatformAuditLog {
    pub id: i64,
    pub admin_id: i64,
    pub organization_id: Option<i64>,
    pub action: String,
    pub payload: serde_json::Value,
    #[default]
    pub created_at: Timestamp,
}
