use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionPaymentMethod {
    AirtelMoney,
    MoovMoney,
    Cash,
    BankTransfer,
}

#[model]
pub struct SubscriptionPayment {
    pub id: i64,
    pub organization_id: i64,
    pub subscription_id: i64,
    pub amount_xaf: i64,
    pub payment_method: SubscriptionPaymentMethod,
    pub reference: Option<String>,
    pub validated_by_admin_id: i64,
    pub idempotency_key: Uuid,
    pub paid_at: Timestamp,
    #[default]
    pub created_at: Timestamp,
}
