use app::models::{OrganizationStatus, Role};
use laravel::testing::prelude::*;

use crate::fixtures::{staff, super_admin, tenant, tenant_with_status};

#[laravel::test]
async fn the_home_page_presents_the_product_to_guests(app: Application) {
    app.get("/").await.assert_inertia().component("Welcome");
}

#[laravel::test]
async fn the_home_page_sends_each_role_to_its_space(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;

    app.get("/").acting_as(&admin).await.assert_redirect_to("/admin");
    app.get("/").acting_as(&a.owner).await.assert_redirect_to("/dashboard");

    let manager = staff(&a.establishment, Role::Manager).await?;
    app.get("/").acting_as(&manager).await.assert_redirect_to("/dashboard");

    for role in [Role::Cashier, Role::Server] {
        let member = staff(&a.establishment, role).await?;
        app.get("/").acting_as(&member).await.assert_redirect_to("/terrain");
    }
    for role in [Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;
        app.get("/").acting_as(&member).await.assert_redirect_to("/preparation");
    }

    Ok(())
}

#[laravel::test]
async fn each_space_opens_only_to_its_roles(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Dashboard");
    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Dashboard");
    app.get("/dashboard")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Dashboard");
    app.get("/terrain")
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .component("Terrain/Home");

    for user in [&a.owner, &manager, &cashier] {
        app.get("/admin").acting_as(user).await.assert_forbidden();
    }
    app.get("/dashboard").acting_as(&cashier).await.assert_forbidden();
    app.get("/dashboard").acting_as(&admin).await.assert_forbidden();
    app.get("/terrain").acting_as(&a.owner).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_admin_overview_counts_organizations_by_status(app: Application) -> laravel::Result<()> {
    tenant().await?;
    tenant_with_status(OrganizationStatus::Suspended).await?;
    let admin = super_admin().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("statuses", 5)
        .contains("statuses", json!({ "status": "suspended", "count": 1 }));

    Ok(())
}

#[laravel::test]
async fn a_suspended_organization_sends_its_staff_to_the_subscription_page(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::Suspended).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.get("/terrain")
        .acting_as(&cashier)
        .await
        .assert_redirect_to("/subscription");
    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_redirect_to("/subscription");

    Ok(())
}
