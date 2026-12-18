use app::models::{OrganizationStatus, Role, Subscription};
use app::testing::as_owner;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::fixtures::{establishment_of, staff, super_admin, tenant, tenant_with_status};

#[laravel::test]
async fn an_owner_sees_every_site_of_their_organization_only(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    establishment_of(&a.organization).await?;
    tenant().await?;

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("auth.user.role", "owner")
        .missing("auth.user.password_hash")
        .equals("tenant.organization.id", a.organization.id)
        .has_count("tenant.establishments", 2)
        .equals("tenant.current_establishment_id", json!(null));

    Ok(())
}

#[laravel::test]
async fn local_staff_are_tied_to_their_own_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.get("/dashboard")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("tenant.establishments", 1)
        .equals("tenant.establishments.0.id", a.establishment.id)
        .equals("tenant.current_establishment_id", a.establishment.id);

    Ok(())
}

#[laravel::test]
async fn the_super_admin_has_no_tenant(app: Application) -> laravel::Result<()> {
    let admin = super_admin().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("auth.user.role", "super_admin")
        .equals("tenant", json!(null));

    Ok(())
}

#[laravel::test]
async fn the_grace_period_shares_the_days_left(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::GracePeriod).await?;
    let now = laravel::now();
    as_owner(async || {
        create!(Subscription::factory() {
            organization: &a.organization,
            ends_at: now.minus(1.day()).timestamp(),
            grace_ends_at: now.plus(47.hours()).timestamp(),
        })
        .await
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("tenant.organization.status", "grace_period")
        .equals("tenant.organization.grace_days_left", 2);

    Ok(())
}

#[laravel::test]
async fn a_read_only_organization_still_shows_its_pages(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("tenant.organization.status", "read_only");

    Ok(())
}
