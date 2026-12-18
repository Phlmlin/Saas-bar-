use app::models::{
    Organization, OrganizationStatus, Plan, PlatformAuditLog, Role, Subscription, SubscriptionPayment, User,
};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant, tenant_with_status};

#[laravel::test]
async fn tenant_users_cannot_reach_the_admin_space(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    for user in [&a.owner, &manager] {
        app.get("/admin/organizations").acting_as(user).await.assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn the_super_admin_lists_every_organization(app: Application) -> laravel::Result<()> {
    tenant().await?;
    tenant().await?;
    let admin = User::factory().super_admin().create().await?;

    app.get("/admin/organizations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Organizations/Index")
        .has_count("organizations", 2);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_reactivates_a_read_only_organization(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let admin = User::factory().super_admin().create().await?;
    let plan = create!(Plan::factory() {
        name: "Multi-Bars",
        slug: "multi-bars",
        max_establishments: 5,
    })
    .await?;

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&admin)
        .json(json!({
            "plan_id": plan.id,
            "billing_cycle": "monthly",
            "amount_xaf": 45000,
            "payment_method": "airtel_money",
            "reference": "AM-2026-0042",
        }))
        .await
        .assert_redirect();

    let organization = Organization::find_or_fail(a.organization.id).await?;
    assert_eq!(organization.status, OrganizationStatus::Active);
    assert_eq!(organization.max_establishments, 5);

    let subscription = Subscription::query()
        .filter(Subscription::organization_id.eq(a.organization.id))
        .first_or_fail()
        .await?;
    assert_eq!(subscription.plan_id, plan.id);
    assert!(subscription.grace_ends_at > subscription.ends_at);

    let payment = SubscriptionPayment::query()
        .filter(SubscriptionPayment::subscription_id.eq(subscription.id))
        .first_or_fail()
        .await?;
    assert_eq!(payment.amount_xaf, 45_000);
    assert_eq!(payment.validated_by_admin_id, admin.id);

    let log = PlatformAuditLog::query()
        .filter(PlatformAuditLog::organization_id.eq(a.organization.id))
        .first_or_fail()
        .await?;
    assert_eq!(log.admin_id, admin.id);
    assert_eq!(log.action, "subscription.activated");
    assert_eq!(log.payload["amount_xaf"], 45_000);

    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "De nouveau ouvert", "is_active": true }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_tenant_cannot_activate_its_own_subscription(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let plan = Plan::factory().create().await?;

    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&a.owner)
        .json(json!({
            "plan_id": plan.id,
            "billing_cycle": "yearly",
            "amount_xaf": 1,
            "payment_method": "cash",
        }))
        .await
        .assert_forbidden();

    app.assert_database_empty("subscriptions").await;
    app.assert_database_empty("platform_audit_logs").await;

    Ok(())
}
