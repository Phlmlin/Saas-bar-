use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How the guest paid on the spot. Nothing is charged online: the till only records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    AirtelMoney,
    MoovMoney,
    Card,
    Tab,
}

/// Append-only: a database trigger rejects every update and delete.
#[model]
pub struct Payment {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub order_id: i64,
    pub shift_id: i64,
    pub recorded_by_user_id: i64,
    pub method: PaymentMethod,
    pub amount_xaf: i64,
    pub reference: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
