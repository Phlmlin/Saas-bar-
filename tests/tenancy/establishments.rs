use app::actions::establishments::{self, OpenEstablishment};
use app::actions::tenancy;
use app::models::{Establishment, Role};
use app::testing::as_owner;
use laravel::db;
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

    app.get("/establishments").acting_as(&manager).await.assert_forbidden();

    app.get(format!("/establishments/{}", a.establishment.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Establishments/Show")
        .equals("establishment.id", a.establishment.id);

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

        app.get("/establishments").acting_as(&member).await.assert_forbidden();

        app.get(format!("/establishments/{}", a.establishment.id))
            .acting_as(&member)
            .await
            .assert_forbidden();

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

#[laravel::test]
async fn a_deactivated_establishment_still_counts_toward_the_plan(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    establishment_of(&a.organization).await?;
    let third = establishment_of(&a.organization).await?;

    app.patch(format!("/establishments/{}", third.id))
        .acting_as(&a.owner)
        .json(json!({ "name": third.name, "is_active": false }))
        .await
        .assert_redirect();

    app.get("/establishments")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("plan.used", 3)
        .equals("plan.max", 3);

    app.post("/establishments")
        .acting_as(&a.owner)
        .json(json!({ "name": "Quatrième bar" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn simultaneous_openings_never_exceed_the_plan(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    establishment_of(&a.organization).await?;

    // Both requests share the test's single database connection, so they run one after the
    // other: this checks the limit holds for the second, not the row lock itself (see below).
    let (first, second) = tokio::join!(
        app.post("/establishments")
            .acting_as(&a.owner)
            .json(json!({ "name": "Bar A" })),
        app.post("/establishments")
            .acting_as(&a.owner)
            .json(json!({ "name": "Bar B" })),
    );
    let statuses = [first.status().as_u16(), second.status().as_u16()];
    assert!(statuses.contains(&302) || statuses.contains(&303), "{statuses:?}");
    assert!(statuses.contains(&403), "{statuses:?}");

    as_owner(async || {
        assert_eq!(
            Establishment::query()
                .filter(Establishment::organization_id.eq(a.organization.id))
                .count()
                .await?,
            3
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn opening_an_establishment_locks_the_organization_row(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    tenancy::set_context(Some(&a.owner)).await?;

    let input = OpenEstablishment {
        name: "Bar verrouillé".into(),
        city: None,
        address: None,
        phone: None,
    };
    establishments::open(a.organization.id, input).await?;

    // A row lock taken with FOR UPDATE shows as RowShareLock on the table for this backend, and
    // makes a second transaction wait until this one ends.
    let locked = db::query!(
        "SELECT EXISTS (
            SELECT FROM pg_locks
            WHERE pid = pg_backend_pid() AND relation = 'organizations'::regclass AND mode = 'RowShareLock'
        )"
    )
    .scalar::<bool>()
    .await?;
    assert_eq!(locked, Some(true));

    Ok(())
}
