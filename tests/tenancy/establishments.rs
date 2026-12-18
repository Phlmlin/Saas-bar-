use app::models::{Establishment, Role};
use app::testing::as_owner;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) -> laravel::Result<()> {
    app.get("/establishments").json(json!({})).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn an_owner_lists_only_their_own_establishments(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let second_bar = establishment_of(&a.organization).await?;

    app.get("/establishments")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Establishments/Index")
        .has_count("establishments", 2)
        .each("establishments", |establishment| {
            establishment.equals("organization_id", a.organization.id).etc()
        });

    assert_ne!(second_bar.organization_id, b.organization.id);

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_read_another_tenants_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;

    app.get(format!("/establishments/{}", b.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_not_found();

    app.get(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Establishments/Show")
        .equals("establishment.id", a.establishment.id);

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_modify_another_tenants_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;

    app.patch(format!("/establishments/{}", b.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Piraté", "is_active": false }))
        .await
        .assert_not_found();

    let untouched = as_owner(async || Establishment::find_or_fail(b.establishment.id).await).await?;
    assert_eq!(untouched.name, b.establishment.name);
    assert!(untouched.is_active);

    Ok(())
}

#[laravel::test]
async fn an_owner_updates_their_own_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Le Maquis du Port", "city": "Libreville", "is_active": true }))
        .await
        .assert_redirect();

    let updated = as_owner(async || Establishment::find_or_fail(a.establishment.id).await).await?;
    assert_eq!(updated.name, "Le Maquis du Port");
    assert_eq!(updated.city.as_deref(), Some("Libreville"));

    Ok(())
}

#[laravel::test]
async fn a_manager_only_reaches_their_own_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let sister_bar = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.get("/establishments")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("establishments", 1)
        .equals("establishments.0.id", a.establishment.id);

    app.get(format!("/establishments/{}", sister_bar.id))
        .acting_as(&manager)
        .await
        .assert_not_found();

    app.patch(format!("/establishments/{}", sister_bar.id))
        .acting_as(&manager)
        .json(json!({ "name": "Renommé", "is_active": true }))
        .await
        .assert_not_found();

    app.patch(format!("/establishments/{}", a.establishment.id))
        .acting_as(&manager)
        .json(json!({ "name": "Renommé", "is_active": true }))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn field_staff_cannot_modify_their_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    for role in [Role::Cashier, Role::Server, Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;

        app.patch(format!("/establishments/{}", a.establishment.id))
            .acting_as(&member)
            .json(json!({ "name": "Renommé", "is_active": true }))
            .await
            .assert_forbidden();

        app.post("/establishments")
            .acting_as(&member)
            .json(json!({ "name": "Nouveau bar" }))
            .await
            .assert_forbidden();
    }

    let untouched = as_owner(async || Establishment::find_or_fail(a.establishment.id).await).await?;
    assert_eq!(untouched.name, a.establishment.name);

    Ok(())
}

#[laravel::test]
async fn an_owner_opens_establishments_up_to_the_plan_limit(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    establishment_of(&a.organization).await?;

    app.post("/establishments")
        .acting_as(&a.owner)
        .json(json!({ "name": "Troisième bar", "city": "Port-Gentil" }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "establishments",
        json!({ "name": "Troisième bar", "organization_id": a.organization.id }),
    )
    .await;

    app.post("/establishments")
        .acting_as(&a.owner)
        .json(json!({ "name": "Quatrième bar" }))
        .await
        .assert_forbidden();

    app.assert_database_missing("establishments", json!({ "name": "Quatrième bar" }))
        .await;

    Ok(())
}
