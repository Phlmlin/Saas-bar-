use app::actions::tenancy;
use app::models::{Establishment, OrganizationStatus, Role, Table, TableStatus};
use app::testing::as_owner;
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant, tenant_with_status};

async fn table(establishment: &Establishment, name: &str, zone: &str) -> laravel::Result<Table> {
    as_owner(async || {
        create!(Table {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            name,
            zone,
            capacity: Some(4),
        })
        .await
    })
    .await
}

async fn reload(table: &Table) -> laravel::Result<Option<Table>> {
    let id = table.id;
    as_owner(async || Table::find(id).await).await
}

async fn tables_of(establishment: &Establishment) -> laravel::Result<Vec<Table>> {
    let id = establishment.id;
    as_owner(async || {
        Table::query()
            .filter(Table::establishment_id.eq(id))
            .order_by(Table::id.asc())
            .get()
            .await
    })
    .await
}

#[laravel::test]
async fn a_manager_lays_out_the_tables_of_their_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let url = format!("/establishments/{}/tables", a.establishment.id);

    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "name": "Table 1", "zone": "Terrasse", "capacity": 6 }))
        .await
        .assert_redirect_to(&url);
    let tables = tables_of(&a.establishment).await?;
    assert_eq!(tables.len(), 1);
    let created = &tables[0];
    assert_eq!(created.organization_id, a.organization.id);
    assert_eq!(created.zone, "Terrasse");
    assert_eq!(created.capacity, Some(6));
    assert_eq!(created.status, TableStatus::Free);

    app.put(format!("/tables/{}", created.id))
        .acting_as(&manager)
        .json(json!({ "name": "VIP 1", "zone": "Espace VIP", "capacity": null }))
        .await
        .assert_redirect_to(&url);
    let renamed = reload(created).await?.expect("the table");
    assert_eq!(renamed.name, "VIP 1");
    assert_eq!(renamed.zone, "Espace VIP");
    assert_eq!(renamed.capacity, None);

    app.get(&url)
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Tables/Index")
        .has_count("tables", 1)
        .has_count("suggested_zones", 3);

    app.delete(format!("/tables/{}", created.id))
        .acting_as(&manager)
        .json(json!({}))
        .await
        .assert_redirect_to(&url);
    assert!(reload(created).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_table_name_is_unique_within_a_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other_site = establishment_of(&a.organization).await?;
    let existing = table(&a.establishment, "Table 1", "Salle").await?;
    let second = table(&a.establishment, "Table 2", "Salle").await?;
    let url = format!("/establishments/{}/tables", a.establishment.id);

    for name in ["Table 1", "table 1", "  TABLE 1 "] {
        app.post(&url)
            .acting_as(&a.owner)
            .json(json!({ "name": name, "zone": "Terrasse" }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["name"]);
    }
    app.put(format!("/tables/{}", second.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Table 1", "zone": "Salle" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    // Keeping its own name is not a clash, and another site may reuse the name.
    app.put(format!("/tables/{}", existing.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Table 1", "zone": "Terrasse", "capacity": 2 }))
        .await
        .assert_redirect();
    app.post(format!("/establishments/{}/tables", other_site.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Table 1", "zone": "Salle" }))
        .await
        .assert_redirect();

    assert_eq!(tables_of(&a.establishment).await?.len(), 2);

    // The unique index holds even for the table owner, which skips the handler's check.
    let duplicate = as_owner(async || {
        create!(Table {
            organization_id: a.organization.id,
            establishment_id: a.establishment.id,
            name: "TABLE 2",
            zone: "Salle",
        })
        .await
    })
    .await;
    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn table_fields_are_checked(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let url = format!("/establishments/{}/tables", a.establishment.id);

    for (field, input) in [
        ("name", json!({ "name": "", "zone": "Salle" })),
        ("name", json!({ "name": "x".repeat(51), "zone": "Salle" })),
        ("zone", json!({ "name": "Table 1", "zone": "" })),
        ("zone", json!({ "name": "Table 1" })),
        ("zone", json!({ "name": "Table 1", "zone": "z".repeat(51) })),
        ("capacity", json!({ "name": "Table 1", "zone": "Salle", "capacity": 0 })),
        (
            "capacity",
            json!({ "name": "Table 1", "zone": "Salle", "capacity": 2.5 }),
        ),
    ] {
        app.post(&url)
            .acting_as(&a.owner)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }

    assert!(tables_of(&a.establishment).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_table_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let seated = table(&a.establishment, "Table 1", "Salle").await?;
    let paying = table(&a.establishment, "Table 2", "Salle").await?;
    as_owner(async || {
        let mut seated = Table::find_or_fail(seated.id).await?;
        update!(seated {
            status: TableStatus::Occupied
        })
        .await?;
        let mut paying = Table::find_or_fail(paying.id).await?;
        update!(paying {
            status: TableStatus::BillRequested
        })
        .await?;
        Ok(())
    })
    .await?;

    for busy in [&seated, &paying] {
        app.delete(format!("/tables/{}", busy.id))
            .acting_as(&a.owner)
            .json(json!({}))
            .await
            .assert_unprocessable()
            .assert_invalid(&["table"]);
        assert!(reload(busy).await?.is_some());
    }

    Ok(())
}

#[laravel::test]
async fn floor_staff_see_the_plan_but_cannot_change_it(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let server = staff(&a.establishment, Role::Server).await?;
    let kitchen = staff(&a.establishment, Role::Kitchen).await?;
    let first = table(&a.establishment, "Table 1", "Salle").await?;
    table(&a.establishment, "Table 2", "Terrasse").await?;

    for member in [&cashier, &server] {
        app.get("/terrain")
            .acting_as(member)
            .await
            .assert_inertia()
            .component("Terrain/Home")
            .has_count("tables", 2)
            .first("tables", |table| {
                table.equals("name", "Table 1").equals("status", "free").etc()
            });
    }
    app.get("/terrain")
        .acting_as(&kitchen)
        .await
        .assert_inertia()
        .equals("tables", serde_json::Value::Null);

    let site = a.establishment.id;
    app.get("/tables").acting_as(&cashier).await.assert_forbidden();
    app.get(format!("/establishments/{site}/tables"))
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.post(format!("/establishments/{site}/tables"))
        .acting_as(&cashier)
        .json(json!({ "name": "Table 9", "zone": "Salle" }))
        .await
        .assert_forbidden();
    app.put(format!("/tables/{}", first.id))
        .acting_as(&server)
        .json(json!({ "name": "Renommée", "zone": "Salle" }))
        .await
        .assert_forbidden();
    app.delete(format!("/tables/{}", first.id))
        .acting_as(&server)
        .json(json!({}))
        .await
        .assert_forbidden();

    assert_eq!(tables_of(&a.establishment).await?.len(), 2);
    assert_eq!(reload(&first).await?.expect("the table").name, "Table 1");

    Ok(())
}

#[laravel::test]
async fn a_manager_cannot_touch_another_sites_tables(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let sister_table = table(&sister_site, "Table 1", "Salle").await?;
    let b_table = table(&b.establishment, "Table 1", "Salle").await?;

    for (site, other) in [(sister_site.id, &sister_table), (b.establishment.id, &b_table)] {
        app.get(format!("/establishments/{site}/tables"))
            .acting_as(&manager)
            .await
            .assert_not_found();
        app.post(format!("/establishments/{site}/tables"))
            .acting_as(&manager)
            .json(json!({ "name": "Piratée", "zone": "Salle" }))
            .await
            .assert_not_found();
        app.put(format!("/tables/{}", other.id))
            .acting_as(&manager)
            .json(json!({ "name": "Piratée", "zone": "Salle" }))
            .await
            .assert_not_found();
        app.delete(format!("/tables/{}", other.id))
            .acting_as(&manager)
            .json(json!({}))
            .await
            .assert_not_found();
    }

    // The owner of another organization is just as blind.
    app.put(format!("/tables/{}", sister_table.id))
        .acting_as(&b.owner)
        .json(json!({ "name": "Piratée", "zone": "Salle" }))
        .await
        .assert_not_found();

    assert_eq!(reload(&sister_table).await?.expect("the table").name, "Table 1");
    assert_eq!(reload(&b_table).await?.expect("the table").name, "Table 1");

    Ok(())
}

#[laravel::test]
async fn the_owner_picks_a_site_before_laying_out_tables(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.get("/tables")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Tables/SelectEstablishment");
    app.get("/tables")
        .acting_as(&a.owner)
        .with_session(json!({ "current_establishment_id": a.establishment.id }))
        .await
        .assert_redirect_to(format!("/establishments/{}/tables", a.establishment.id));
    app.get("/tables")
        .acting_as(&manager)
        .await
        .assert_redirect_to(format!("/establishments/{}/tables", a.establishment.id));

    Ok(())
}

#[laravel::test]
async fn a_read_only_organization_keeps_its_floor_plan_frozen(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let first = table(&a.establishment, "Table 1", "Salle").await?;

    app.get(format!("/establishments/{}/tables", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_ok();
    app.post(format!("/establishments/{}/tables", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Table 2", "zone": "Salle" }))
        .await
        .assert_forbidden();
    app.delete(format!("/tables/{}", first.id))
        .acting_as(&a.owner)
        .json(json!({}))
        .await
        .assert_forbidden();

    assert_eq!(tables_of(&a.establishment).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_table_never_moves_to_another_tenants_site(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;

    // The composite foreign key holds even for the table owner, which skips row level security.
    let crossed = as_owner(async || {
        create!(Table {
            organization_id: a.organization.id,
            establishment_id: b.establishment.id,
            name: "Infiltrée",
            zone: "Salle",
        })
        .await
    })
    .await;
    assert!(crossed.is_err());

    Ok(())
}

#[laravel::test]
async fn tables_stay_inside_their_tenant_and_site(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let own = table(&a.establishment, "Table 1", "Salle").await?;
    let sister = table(&sister_site, "Table 1", "Salle").await?;
    let foreign = table(&b.establishment, "Table 1", "Salle").await?;

    tenancy::set_context(Some(&a.owner)).await?;
    assert_eq!(ids().await?, [own.id, sister.id]);

    tenancy::set_context(Some(&cashier)).await?;
    assert_eq!(ids().await?, [own.id]);

    let foreign_id = foreign.id;
    let renamed = db::query!("UPDATE tables SET name = 'Piratée' WHERE id = {foreign_id}")
        .update()
        .await?;
    assert_eq!(renamed, 0);
    let (b_organization, b_establishment) = (b.organization.id, b.establishment.id);
    let inserted = db::transaction(async |_| {
        db::query!(
            "INSERT INTO tables (organization_id, establishment_id, name, zone)
            VALUES ({b_organization}, {b_establishment}, 'Infiltrée', 'Salle')"
        )
        .statement()
        .await
        .map(|_| ())
    })
    .await;
    assert!(inserted.is_err());

    Ok(())
}

async fn ids() -> laravel::Result<Vec<i64>> {
    db::table("tables").order_by("id").pluck("id").await
}
