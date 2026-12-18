use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::{Organization, Plan, User};

/// Days an organization keeps writing after its subscription ends.
pub const GRACE_PERIOD_DAYS: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BillingCycle {
    Monthly,
    Yearly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Active,
    GracePeriod,
    Expired,
    Cancelled,
}

#[model]
pub struct Subscription {
    pub id: i64,
    pub organization_id: i64,
    pub plan_id: i64,
    pub billing_cycle: BillingCycle,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub grace_ends_at: Timestamp,
    #[default]
    pub status: SubscriptionStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub plan: BelongsTo<Plan>,
}

pub struct SubscriptionPolicy;

#[policy]
impl SubscriptionPolicy {
    pub fn view(user: &User, subscription: &Subscription) -> Access {
        if user.organization_id == Some(subscription.organization_id) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Subscription)]
pub struct SubscriptionFactory;

impl SubscriptionFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Subscription> {
        let starts_at = laravel::now();
        let ends_at = starts_at.plus(1.month());

        create!(Subscription {
            organization: Organization::factory(),
            plan: Plan::factory(),
            billing_cycle: BillingCycle::Monthly,
            starts_at: starts_at.timestamp(),
            ends_at: ends_at.timestamp(),
            grace_ends_at: ends_at.plus(GRACE_PERIOD_DAYS.days()).timestamp(),
        })
    }
}
