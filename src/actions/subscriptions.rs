use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use crate::actions::audit;
use crate::models::{
    BillingCycle, GRACE_PERIOD_DAYS, Organization, OrganizationStatus, Plan, Subscription, SubscriptionPayment,
    SubscriptionPaymentMethod, SubscriptionStatus, User,
};

/// Super admin routes are guarded by `ensure_super_admin`, so any signed-in caller here is one.
#[laravel::input]
#[validate(authenticated)]
pub struct ActivateSubscription {
    #[validate(exists(Plan::id))]
    pub plan_id: i64,
    pub billing_cycle: BillingCycle,
    #[validate(min_value(1))]
    pub amount_xaf: i64,
    pub payment_method: SubscriptionPaymentMethod,
    #[validate(max_length(255))]
    pub reference: Option<String>,
}

/// Records a payment received outside the application and opens the matching period.
/// A renewal paid before the current period ends starts when that period ends.
pub async fn activate(
    admin: &User,
    organization: &mut Organization,
    input: ActivateSubscription,
) -> laravel::Result<Subscription> {
    let plan = Plan::find_or_fail(input.plan_id).await?;
    let now = laravel::now();

    db::transaction(async |_| {
        let current_end = Subscription::query()
            .filter(
                Subscription::organization_id.eq(organization.id) & Subscription::status.eq(SubscriptionStatus::Active),
            )
            .order_by(Subscription::ends_at.desc())
            .first()
            .await?
            .map(|subscription| subscription.ends_at)
            .filter(|ends_at| *ends_at > now.timestamp());

        let starts_at = match current_end {
            Some(ends_at) => ends_at.in_tz("UTC")?,
            None => now.clone(),
        };
        let ends_at = match input.billing_cycle {
            BillingCycle::Monthly => starts_at.plus(1.month()),
            BillingCycle::Yearly => starts_at.plus(1.year()),
        };

        let subscription = create!(Subscription {
            organization_id: organization.id,
            plan_id: plan.id,
            billing_cycle: input.billing_cycle,
            starts_at: starts_at.timestamp(),
            ends_at: ends_at.timestamp(),
            grace_ends_at: ends_at.plus(GRACE_PERIOD_DAYS.days()).timestamp(),
        })
        .await?;

        let payment = create!(SubscriptionPayment {
            organization_id: organization.id,
            subscription_id: subscription.id,
            amount_xaf: input.amount_xaf,
            payment_method: input.payment_method,
            reference: input.reference.clone(),
            validated_by_admin_id: admin.id,
            paid_at: now.timestamp(),
        })
        .await?;

        update!(organization {
            status: OrganizationStatus::Active,
            max_establishments: plan.max_establishments,
        })
        .await?;

        audit::record_platform_action(
            admin,
            Some(organization.id),
            "subscription.activated",
            json!({
                "subscription_id": subscription.id,
                "payment_id": payment.id,
                "plan": plan.slug,
                "billing_cycle": input.billing_cycle,
                "amount_xaf": input.amount_xaf,
                "payment_method": input.payment_method,
                "ends_at": subscription.ends_at,
            }),
        )
        .await?;

        Ok(subscription)
    })
    .await
}
