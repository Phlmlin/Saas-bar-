use app::models::{OrganizationStatus, Role, User};
use app::testing::as_owner;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, super_admin, tenant, tenant_with_status};

#[laravel::test]
async fn a_read_only_organization_keeps_reading_but_cannot_write(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.get("/establishments").acting_as(&a.owner).await.assert_ok();
    app.get(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_ok();
    app.get("/subscription").acting_as(&a.owner).await.assert_ok();

    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Renommé", "is_active": true }))
        .await
        .assert_forbidden();
    app.post("/establishments")
        .acting_as(&a.owner)
        .json(json!({ "name": "Nouveau bar" }))
        .await
        .assert_forbidden();
    app.patch("/organization")
        .acting_as(&a.owner)
        .json(json!({ "name": "Renommé", "owner_name": "X" }))
        .await
        .assert_forbidden();
    app.patch(format!("/users/{}", cashier.id))
        .acting_as(&a.owner)
        .json(json!({
            "name": "Renommé",
            "role": "cashier",
            "establishment_id": a.establishment.id,
            "is_active": true,
        }))
        .await
        .assert_forbidden();

    app.assert_database_missing("establishments", json!({ "name": "Renommé" }))
        .await;
    app.assert_database_missing("establishments", json!({ "name": "Nouveau bar" }))
        .await;
    app.assert_database_missing("organizations", json!({ "name": "Renommé" }))
        .await;
    app.assert_database_missing("users", json!({ "name": "Renommé" })).await;

    Ok(())
}

/// The cashier is blocked on every resource of this foundation: organization, establishments,
/// staff accounts and subscriptions (which only the super admin may write).
#[laravel::test]
async fn a_cashier_of_a_read_only_organization_writes_nothing(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.patch("/organization")
        .acting_as(&cashier)
        .json(json!({ "name": "Renommé", "owner_name": "X" }))
        .await
        .assert_forbidden();
    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&cashier)
        .json(json!({ "name": "Renommé", "is_active": true }))
        .await
        .assert_forbidden();
    app.post("/establishments")
        .acting_as(&cashier)
        .json(json!({ "name": "Renommé" }))
        .await
        .assert_forbidden();
    app.patch(format!("/users/{}", cashier.id))
        .acting_as(&cashier)
        .json(json!({
            "name": "Renommé",
            "role": "manager",
            "establishment_id": a.establishment.id,
            "is_active": true,
        }))
        .await
        .assert_forbidden();
    app.post(format!("/admin/organizations/{}/subscriptions", a.organization.id))
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_forbidden();

    app.assert_database_missing("organizations", json!({ "name": "Renommé" }))
        .await;
    app.assert_database_missing("establishments", json!({ "name": "Renommé" }))
        .await;
    app.assert_database_has("users", json!({ "id": cashier.id, "role": "cashier" }))
        .await;
    app.assert_database_empty("subscriptions").await;

    Ok(())
}

#[laravel::test]
async fn a_suspended_organization_only_reaches_its_subscription_and_logout(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::Suspended).await?;

    app.get("/establishments")
        .acting_as(&a.owner)
        .await
        .assert_redirect_to("/subscription");
    app.get("/organization")
        .acting_as(&a.owner)
        .header("Accept", "application/json")
        .await
        .assert_forbidden();
    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Renommé", "is_active": true }))
        .await
        .assert_forbidden();

    app.get("/subscription")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Subscription/Show")
        .equals("organization_status", "suspended")
        .equals("status", json!(null));

    app.delete("/session")
        .acting_as(&a.owner)
        .await
        .assert_redirect()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn organizations_in_trial_or_grace_period_keep_writing(app: Application) -> laravel::Result<()> {
    for status in [OrganizationStatus::Trial, OrganizationStatus::GracePeriod] {
        let a = tenant_with_status(status).await?;

        app.patch(format!("/establishments/{}", a.establishment.id))
            .acting_as(&a.owner)
            .json(json!({ "name": "Ouvert", "is_active": true }))
            .await
            .assert_redirect();
    }

    Ok(())
}

#[laravel::test]
async fn a_deactivated_account_is_locked_out(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let former = as_owner(async || {
        User::factory()
            .working_at(&a.establishment, Role::Server)
            .inactive()
            .create()
            .await
    })
    .await?;

    app.get("/establishments").acting_as(&former).await.assert_forbidden();
    app.get("/subscription").acting_as(&former).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_super_admin_is_not_a_tenant_user(app: Application) -> laravel::Result<()> {
    tenant().await?;
    let admin = super_admin().await?;

    app.get("/establishments").acting_as(&admin).await.assert_forbidden();
    app.get("/users").acting_as(&admin).await.assert_forbidden();

    Ok(())
}
