use app::models::{Organization, OrganizationStatus, Role};
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant, tenant_with_status};

#[laravel::test]
async fn each_user_sees_only_their_own_organization(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    tenant().await?;

    app.get("/organization")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Organization/Show")
        .equals("organization.id", a.organization.id);

    Ok(())
}

#[laravel::test]
async fn only_the_owner_updates_the_organization(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let form = json!({ "name": "Groupe Akanda", "owner_name": "Mme Ndong" });

    app.patch("/organization")
        .acting_as(&manager)
        .json(form.clone())
        .await
        .assert_forbidden();
    assert_eq!(
        Organization::find_or_fail(a.organization.id).await?.name,
        a.organization.name
    );

    app.patch("/organization")
        .acting_as(&a.owner)
        .json(form)
        .await
        .assert_redirect();
    assert_eq!(
        Organization::find_or_fail(a.organization.id).await?.name,
        "Groupe Akanda"
    );

    Ok(())
}

#[laravel::test]
async fn only_the_owner_views_organization_and_subscription(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    for role in [Role::Manager, Role::Cashier, Role::Server, Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;

        app.get("/organization").acting_as(&member).await.assert_forbidden();
        app.get("/subscription").acting_as(&member).await.assert_forbidden();
    }

    app.get("/organization").acting_as(&a.owner).await.assert_ok();
    app.get("/subscription").acting_as(&a.owner).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn suspended_staff_can_reach_the_subscription_notice(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::Suspended).await?;

    for role in [Role::Manager, Role::Cashier] {
        let member = staff(&a.establishment, role).await?;

        app.get("/dashboard")
            .acting_as(&member)
            .await
            .assert_redirect_to("/subscription");

        app.get("/subscription")
            .acting_as(&member)
            .await
            .assert_inertia()
            .component("Subscription/Show")
            .equals("organization_status", "suspended");
    }

    Ok(())
}
