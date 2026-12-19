use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str;

use crate::actions::subscriptions::{self, ActivateSubscription};
use crate::http::handlers::admin::organizations;
use crate::models::{Organization, Plan, Subscription, SubscriptionPayment, User};

const RECENT_PAYMENTS: u64 = 5;

/// The validation form. Each opening carries a fresh idempotency key, which the form sends back
/// unchanged on a double click or a retry, so one opening records at most one payment.
pub async fn create(organization: Organization) -> laravel::Result<Page> {
    let plans = Plan::query()
        .filter(Plan::is_active.eq(true))
        .order_by(Plan::price_monthly_xaf.asc())
        .order_by(Plan::id.asc())
        .get()
        .await?;
    let subscription = Subscription::query()
        .filter(Subscription::organization_id.eq(organization.id))
        .with(Subscription::plan)
        .order_by(Subscription::ends_at.desc())
        .first()
        .await?;
    let payments = SubscriptionPayment::query()
        .filter(SubscriptionPayment::organization_id.eq(organization.id))
        .order_by(SubscriptionPayment::paid_at.desc())
        .order_by(SubscriptionPayment::id.desc())
        .limit(RECENT_PAYMENTS)
        .get()
        .await?;

    Ok(inertia::render(
        "Admin/Organizations/Subscriptions/Create",
        props! {
            organization,
            plans,
            subscription,
            payments,
            "idempotency_key" => str::uuid(),
        },
    ))
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    mut organization: Organization,
    Valid(input): Valid<ActivateSubscription>,
) -> laravel::Result<Redirect> {
    let subscription = subscriptions::activate(&admin, &mut organization, input).await?;

    // Dates are shown in Gabon's time, like the rest of the interface.
    let ends_on = subscription.ends_at.in_tz("Africa/Libreville")?.format("%d/%m/%Y");
    let status = format!(
        "Paiement validé pour {} : abonnement actif jusqu'au {ends_on}.",
        organization.name
    );

    Ok(redirect!(organizations::index).with("status", status))
}
