use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::validation::invalid;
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
    /// Generated once per form submission by the caller, and sent again unchanged on any retry.
    #[validate(
        required.message("La clé de validation manque : rouvrez le formulaire."),
        invalid = "La clé de validation est invalide : rouvrez le formulaire."
    )]
    pub idempotency_key: Uuid,
    #[validate(
        required.message("Choisissez un forfait."),
        exists(Plan::id).message("Choisissez un forfait proposé.")
    )]
    pub plan_id: i64,
    #[validate(
        required.message("Choisissez la durée de l'abonnement."),
        invalid = "Choisissez une durée proposée."
    )]
    pub billing_cycle: BillingCycle,
    #[validate(
        required.message("Saisissez le montant reçu."),
        min_value(1).message("Le montant reçu doit être positif."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub amount_xaf: i64,
    #[validate(
        required.message("Choisissez le moyen de paiement."),
        invalid = "Choisissez un moyen de paiement proposé."
    )]
    pub payment_method: SubscriptionPaymentMethod,
    #[validate(max_length(255).message("La référence ne peut pas dépasser 255 caractères."))]
    pub reference: Option<String>,
}

/// Records a payment received outside the application and opens the matching period.
/// A renewal paid before the current period ends starts when that period ends.
///
/// Sending the same `idempotency_key` again with the same data returns the subscription it
/// opened, without recording anything new.
pub async fn activate(
    admin: &User,
    organization: &mut Organization,
    mut input: ActivateSubscription,
) -> laravel::Result<Subscription> {
    input.reference = normalize_reference(input.reference.as_deref());
    let plan = Plan::find_or_fail(input.plan_id).await?;

    let recorded = db::transaction(async |_| {
        // Serializes validations for one organization, so a concurrent request waits here and
        // then sees the payment the first one committed.
        Organization::query()
            .filter(Organization::id.eq(organization.id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if let Some(subscription) = previously_recorded(organization, &input).await? {
            return Ok(subscription);
        }

        ensure_recordable(&plan, &input)?;
        record(admin, organization, &plan, &input).await
    })
    .await;

    match recorded {
        // The unique indexes are the last line of defence when the lock was bypassed. The failed
        // transaction is already rolled back, so the winning row can be read and judged.
        Err(error) if db::is_unique_violation(&error) => match previously_recorded(organization, &input).await? {
            Some(subscription) => Ok(subscription),
            None => Err(error),
        },
        result => result,
    }
}

/// Rules for a new payment only, so that replaying one recorded earlier still returns it.
fn ensure_recordable(plan: &Plan, input: &ActivateSubscription) -> laravel::Result<()> {
    if !plan.is_active {
        invalid!(plan_id => "Ce forfait n'est plus proposé : choisissez un forfait actif.");
    }
    // A mobile money or bank transfer always has a transaction number to check it against.
    if input.payment_method != SubscriptionPaymentMethod::Cash && input.reference.is_none() {
        invalid!(reference => "Saisissez la référence de la transaction.");
    }

    Ok(())
}

/// Trims and uppercases a transaction reference so the same transfer always matches itself.
pub fn normalize_reference(reference: Option<&str>) -> Option<String> {
    reference
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .map(str::to_uppercase)
}

/// Finds the subscription a replay of this request already opened, or rejects a key or a
/// reference that another validation used.
async fn previously_recorded(
    organization: &Organization,
    input: &ActivateSubscription,
) -> laravel::Result<Option<Subscription>> {
    if let Some(payment) = SubscriptionPayment::query()
        .filter(SubscriptionPayment::idempotency_key.eq(input.idempotency_key))
        .first()
        .await?
    {
        let subscription = Subscription::find_or_fail(payment.subscription_id).await?;
        let same_request = payment.organization_id == organization.id
            && payment.amount_xaf == input.amount_xaf
            && payment.payment_method == input.payment_method
            && payment.reference == input.reference
            && subscription.plan_id == input.plan_id
            && subscription.billing_cycle == input.billing_cycle;

        if !same_request {
            invalid!(idempotency_key => "Cette clé de validation a déjà servi pour un autre paiement.");
        }

        return Ok(Some(subscription));
    }

    if let Some(reference) = &input.reference {
        let taken = SubscriptionPayment::query()
            .filter(
                SubscriptionPayment::payment_method.eq(input.payment_method)
                    & SubscriptionPayment::reference.eq(reference.as_str()),
            )
            .exists()
            .await?;

        if taken {
            invalid!(reference => "Cette référence de paiement est déjà enregistrée.");
        }
    }

    Ok(None)
}

async fn record(
    admin: &User,
    organization: &mut Organization,
    plan: &Plan,
    input: &ActivateSubscription,
) -> laravel::Result<Subscription> {
    let now = laravel::now();

    let current_end = Subscription::query()
        .filter(Subscription::organization_id.eq(organization.id) & Subscription::status.eq(SubscriptionStatus::Active))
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
        idempotency_key: input.idempotency_key,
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
            "idempotency_key": input.idempotency_key,
            "plan": plan.slug,
            "billing_cycle": input.billing_cycle,
            "amount_xaf": input.amount_xaf,
            "payment_method": input.payment_method,
            "ends_at": subscription.ends_at,
        }),
    )
    .await?;

    Ok(subscription)
}
