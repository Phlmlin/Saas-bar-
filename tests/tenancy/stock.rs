use app::actions::{stock, tenancy};
use app::models::{Category, Destination, OrganizationStatus, Product, Role, StockMovement, StockMovementType, User};
use app::testing::as_owner;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

use crate::fixtures::{category, establishment_of, product, staff, tenant, tenant_with_status};

/// A beer sold by the bottle and bought in cases of 24.
async fn beer_in_cases(category: &Category) -> laravel::Result<Product> {
    as_owner(async || {
        create!(Product {
            organization_id: category.organization_id,
            establishment_id: category.establishment_id,
            category_id: category.id,
            name: "33 Export",
            sale_price_xaf: 1_200_i64,
            destination: Destination::Bar,
            stock_unit: "bouteille",
            pack_size: 24,
        })
        .await
    })
    .await
}

async fn reload(product: &Product) -> laravel::Result<Product> {
    as_owner(async || Product::find_or_fail(product.id).await).await
}

async fn movements_of(product: &Product) -> laravel::Result<Vec<StockMovement>> {
    let id = product.id;
    as_owner(async || {
        StockMovement::query()
            .filter(StockMovement::product_id.eq(id))
            .order_by(StockMovement::id.asc())
            .get()
            .await
    })
    .await
}

/// Puts `quantity` in stock through a purchase, the only way stock comes in.
async fn stocked(user: &User, product: &Product, quantity: i64) -> laravel::Result<()> {
    let establishment =
        as_owner(async || app::models::Establishment::find_or_fail(product.establishment_id).await).await?;
    as_owner(async || {
        stock::purchase(user, &establishment, product.id, 0, Decimal::from(quantity), None).await?;
        Ok(())
    })
    .await
}

fn qty(value: i64) -> Decimal {
    Decimal::from(value)
}

#[laravel::test]
async fn a_purchase_in_cases_adds_whole_cases_and_loose_units(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let export = beer_in_cases(&beers).await?;

    app.post(format!("/establishments/{}/purchases", a.establishment.id))
        .acting_as(&manager)
        .json(json!({ "product_id": export.id, "packs": 2, "units": "3", "reason": "Livraison SOBRAGA" }))
        .await
        .assert_redirect_to(format!("/establishments/{}/stock-movements", a.establishment.id));

    assert_eq!(reload(&export).await?.stock_quantity, qty(51));
    let movements = movements_of(&export).await?;
    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].kind, StockMovementType::Purchase);
    assert_eq!(movements[0].quantity_delta, qty(51));
    assert_eq!(movements[0].user_id, manager.id);
    assert_eq!(movements[0].organization_id, a.organization.id);
    assert_eq!(movements[0].establishment_id, a.establishment.id);
    assert_eq!(movements[0].reason.as_deref(), Some("Livraison SOBRAGA"));

    Ok(())
}

#[laravel::test]
async fn a_purchase_needs_a_quantity(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let beers = category(&a.establishment, "Bières").await?;
    let export = beer_in_cases(&beers).await?;
    let url = format!("/establishments/{}/purchases", a.establishment.id);

    for (field, input) in [
        ("units", json!({ "product_id": export.id })),
        ("units", json!({ "product_id": export.id, "packs": 0, "units": "0" })),
        ("packs", json!({ "product_id": export.id, "packs": -1, "units": "30" })),
        ("units", json!({ "product_id": export.id, "units": "-2" })),
        ("units", json!({ "product_id": export.id, "units": "1.555" })),
        ("product_id", json!({ "packs": 1 })),
    ] {
        app.post(&url)
            .acting_as(&a.owner)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }

    assert!(movements_of(&export).await?.is_empty());
    assert_eq!(reload(&export).await?.stock_quantity, qty(0));

    Ok(())
}

#[laravel::test]
async fn a_loss_needs_a_reason_and_never_takes_the_stock_below_zero(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    stocked(&manager, &regab, 5).await?;
    let url = format!("/establishments/{}/losses", a.establishment.id);

    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "product_id": regab.id, "quantity": "1" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["reason"]);
    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "product_id": regab.id, "quantity": "6", "reason": "Casse" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["quantity"]);
    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "product_id": regab.id, "quantity": "0", "reason": "Casse" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["quantity"]);

    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "product_id": regab.id, "quantity": "2", "reason": "Casier tombé" }))
        .await
        .assert_redirect();

    assert_eq!(reload(&regab).await?.stock_quantity, qty(3));
    let movements = movements_of(&regab).await?;
    assert_eq!(movements.len(), 2);
    assert_eq!(movements[1].kind, StockMovementType::Loss);
    assert_eq!(movements[1].quantity_delta, qty(-2));
    assert_eq!(movements[1].reason.as_deref(), Some("Casier tombé"));

    // The whole remaining stock may still be written off.
    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "product_id": regab.id, "quantity": "3", "reason": "Lot périmé" }))
        .await
        .assert_redirect();
    assert_eq!(reload(&regab).await?.stock_quantity, qty(0));

    Ok(())
}

#[laravel::test]
async fn an_inventory_records_only_the_gaps(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    let castel = product(&beers, "Castel").await?;
    let flag = product(&beers, "Flag").await?;
    stocked(&manager, &regab, 10).await?;
    stocked(&manager, &castel, 4).await?;

    app.post(format!("/establishments/{}/inventories", a.establishment.id))
        .acting_as(&manager)
        .json(json!({
            "reason": "Inventaire de fin de mois",
            "counts": [
                { "product_id": regab.id, "counted_quantity": "8" },
                { "product_id": castel.id, "counted_quantity": "4" },
                { "product_id": flag.id, "counted_quantity": null },
            ],
        }))
        .await
        .assert_redirect_to(format!("/establishments/{}/stock-movements", a.establishment.id))
        .assert_session_has("status", "Inventaire enregistré : 1 écart corrigé.");

    assert_eq!(reload(&regab).await?.stock_quantity, qty(8));
    let regab_movements = movements_of(&regab).await?;
    assert_eq!(regab_movements.len(), 2);
    assert_eq!(regab_movements[1].kind, StockMovementType::InventoryAdjustment);
    assert_eq!(regab_movements[1].quantity_delta, qty(-2));
    assert_eq!(regab_movements[1].reason.as_deref(), Some("Inventaire de fin de mois"));

    assert_eq!(movements_of(&castel).await?.len(), 1);
    assert!(movements_of(&flag).await?.is_empty());

    // A count above the theoretical stock brings it up.
    app.post(format!("/establishments/{}/inventories", a.establishment.id))
        .acting_as(&manager)
        .json(json!({
            "reason": "Recomptage",
            "counts": [{ "product_id": flag.id, "counted_quantity": "2.5" }],
        }))
        .await
        .assert_redirect();
    assert_eq!(reload(&flag).await?.stock_quantity, "2.5".parse::<Decimal>()?);

    Ok(())
}

#[laravel::test]
async fn an_inventory_is_checked_line_by_line(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    let sister_beers = category(&sister_site, "Bières").await?;
    let sister_castel = product(&sister_beers, "Castel").await?;
    let url = format!("/establishments/{}/inventories", a.establishment.id);

    app.post(&url)
        .acting_as(&a.owner)
        .json(json!({ "reason": "Inventaire", "counts": [{ "product_id": regab.id, "counted_quantity": "-1" }] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["counts.0.counted_quantity"]);
    app.post(&url)
        .acting_as(&a.owner)
        .json(json!({ "counts": [{ "product_id": regab.id, "counted_quantity": "3" }] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["reason"]);
    app.post(&url)
        .acting_as(&a.owner)
        .json(json!({ "reason": "Inventaire", "counts": [{ "product_id": regab.id, "counted_quantity": null }] }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["counts"]);

    // A product of another site rejects the whole count, including the lines before it.
    app.post(&url)
        .acting_as(&a.owner)
        .json(json!({
            "reason": "Inventaire",
            "counts": [
                { "product_id": regab.id, "counted_quantity": "7" },
                { "product_id": sister_castel.id, "counted_quantity": "3" },
            ],
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["counts.1.product_id"]);

    assert!(movements_of(&regab).await?.is_empty());
    assert_eq!(reload(&regab).await?.stock_quantity, qty(0));
    assert!(movements_of(&sister_castel).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn field_staff_cannot_manage_the_stock(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    let site = a.establishment.id;

    app.get("/stock").acting_as(&cashier).await.assert_forbidden();
    for page in [
        "stock-movements",
        "purchases/create",
        "losses/create",
        "inventories/create",
    ] {
        app.get(format!("/establishments/{site}/{page}"))
            .acting_as(&cashier)
            .await
            .assert_forbidden();
    }
    app.post(format!("/establishments/{site}/purchases"))
        .acting_as(&cashier)
        .json(json!({ "product_id": regab.id, "units": "12" }))
        .await
        .assert_forbidden();

    assert!(movements_of(&regab).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_manager_cannot_touch_another_sites_stock(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let sister_beers = category(&sister_site, "Bières").await?;
    let sister_castel = product(&sister_beers, "Castel").await?;
    let b_beers = category(&b.establishment, "Bières").await?;
    let b_flag = product(&b_beers, "Flag").await?;

    for (site, product) in [(sister_site.id, &sister_castel), (b.establishment.id, &b_flag)] {
        app.get(format!("/establishments/{site}/stock-movements"))
            .acting_as(&manager)
            .await
            .assert_not_found();
        app.post(format!("/establishments/{site}/purchases"))
            .acting_as(&manager)
            .json(json!({ "product_id": product.id, "units": "12" }))
            .await
            .assert_not_found();
        app.post(format!("/establishments/{site}/losses"))
            .acting_as(&manager)
            .json(json!({ "product_id": product.id, "quantity": "1", "reason": "Casse" }))
            .await
            .assert_not_found();
        app.post(format!("/establishments/{site}/inventories"))
            .acting_as(&manager)
            .json(json!({ "reason": "Inventaire", "counts": [{ "product_id": product.id, "counted_quantity": "9" }] }))
            .await
            .assert_not_found();

        // Through their own site, a product of another site is just unknown.
        app.post(format!("/establishments/{}/purchases", a.establishment.id))
            .acting_as(&manager)
            .json(json!({ "product_id": product.id, "units": "12" }))
            .await
            .assert_unprocessable()
            .assert_invalid(&["product_id"]);
    }

    // The owner of another organization is just as blind.
    app.get(format!("/establishments/{}/stock-movements", a.establishment.id))
        .acting_as(&b.owner)
        .await
        .assert_not_found();

    assert!(movements_of(&sister_castel).await?.is_empty());
    assert!(movements_of(&b_flag).await?.is_empty());
    assert_eq!(reload(&sister_castel).await?.stock_quantity, qty(0));

    Ok(())
}

#[laravel::test]
async fn a_read_only_organization_keeps_its_stock_frozen(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;

    app.get(format!("/establishments/{}/stock-movements", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_ok();
    app.post(format!("/establishments/{}/purchases", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "product_id": regab.id, "units": "12" }))
        .await
        .assert_forbidden();

    assert!(movements_of(&regab).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn the_stock_page_lists_levels_and_the_journal(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    product(&beers, "Castel").await?;
    stocked(&a.owner, &regab, 12).await?;
    stocked(&manager, &regab, 6).await?;

    app.get("/stock")
        .acting_as(&manager)
        .await
        .assert_redirect_to(format!("/establishments/{}/stock-movements", a.establishment.id));
    app.get("/stock")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Stock/SelectEstablishment");

    app.get(format!("/establishments/{}/stock-movements", a.establishment.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Stock/Index")
        .has_count("products", 2)
        .has_count("movements", 2)
        .first("movements", |movement| {
            movement
                .equals("type", "purchase")
                .equals("product_name", "Régab")
                .equals("author", manager.name.clone())
                .etc()
        })
        // A manager cannot read the owner's account, so the owner's movement has no author name.
        .equals("movements.1.author", serde_json::Value::Null);

    // The owner sees every author of their organization.
    app.get(format!("/establishments/{}/stock-movements", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("movements.1.author", a.owner.name.clone());

    Ok(())
}

#[laravel::test]
async fn the_inventory_form_never_shows_the_theoretical_stock(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let beers = category(&a.establishment, "Bières").await?;
    product(&beers, "Régab").await?;

    app.get(format!("/establishments/{}/inventories/create", a.establishment.id))
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Stock/Inventory")
        .has_count("products", 1)
        .missing("products.0.stock_quantity");

    Ok(())
}

#[laravel::test]
async fn stock_movements_are_append_only(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let beers = category(&a.establishment, "Bières").await?;
    let regab = product(&beers, "Régab").await?;
    stocked(&a.owner, &regab, 12).await?;
    let id = movements_of(&regab).await?[0].id;

    // The runtime role has no UPDATE or DELETE privilege on the table.
    tenancy::set_context(Some(&a.owner)).await?;
    assert!(
        refused(db::query!(
            "UPDATE stock_movements SET quantity_delta = 99 WHERE id = {id}"
        ))
        .await
    );
    assert!(refused(db::query!("DELETE FROM stock_movements WHERE id = {id}")).await);

    // The trigger holds for the table owner too.
    as_owner(async || {
        assert!(
            refused(db::query!(
                "UPDATE stock_movements SET quantity_delta = 99 WHERE id = {id}"
            ))
            .await
        );
        assert!(refused(db::query!("DELETE FROM stock_movements WHERE id = {id}")).await);
        assert!(refused(db::query!("TRUNCATE stock_movements")).await);
        Ok(())
    })
    .await?;

    assert_eq!(movements_of(&regab).await?[0].quantity_delta, qty(12));

    Ok(())
}

#[laravel::test]
async fn stock_movements_stay_inside_their_tenant_and_site(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let a_regab = product(&category(&a.establishment, "Bières").await?, "Régab").await?;
    let sister_castel = product(&category(&sister_site, "Bières").await?, "Castel").await?;
    let b_flag = product(&category(&b.establishment, "Bières").await?, "Flag").await?;
    stocked(&a.owner, &a_regab, 1).await?;
    stocked(&a.owner, &sister_castel, 1).await?;
    stocked(&b.owner, &b_flag, 1).await?;

    tenancy::set_context(Some(&a.owner)).await?;
    assert_eq!(db::table("stock_movements").count().await?, 2);

    tenancy::set_context(Some(&manager)).await?;
    assert_eq!(db::table("stock_movements").count().await?, 1);

    let (organization, establishment, product, owner) = (a.organization.id, a.establishment.id, a_regab.id, a.owner.id);
    // A movement is signed by the user who records it, never on someone else's behalf.
    assert!(
        refused(db::query!(
            "INSERT INTO stock_movements (organization_id, establishment_id, product_id, user_id, type, quantity_delta)
            VALUES ({organization}, {establishment}, {product}, {owner}, 'purchase', 1)"
        ))
        .await
    );
    let (b_organization, b_establishment, b_product, manager_id) =
        (b.organization.id, b.establishment.id, b_flag.id, manager.id);
    assert!(
        refused(db::query!(
            "INSERT INTO stock_movements (organization_id, establishment_id, product_id, user_id, type, quantity_delta)
            VALUES ({b_organization}, {b_establishment}, {b_product}, {manager_id}, 'purchase', 1)"
        ))
        .await
    );

    Ok(())
}

#[laravel::test]
async fn a_movement_locks_its_product_row(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let regab = product(&category(&a.establishment, "Bières").await?, "Régab").await?;
    tenancy::set_context(Some(&a.owner)).await?;

    stock::purchase(&a.owner, &a.establishment, regab.id, 0, qty(6), None).await?;

    // A row lock taken with FOR UPDATE shows as RowShareLock on the table for this backend, and
    // makes a second movement on the same product wait until this one ends. The test harness runs
    // on one connection, so the wait itself is not exercised here.
    let locked = db::query!(
        "SELECT EXISTS (
            SELECT FROM pg_locks
            WHERE pid = pg_backend_pid() AND relation = 'products'::regclass AND mode = 'RowShareLock'
        )"
    )
    .scalar::<bool>()
    .await?;
    assert_eq!(locked, Some(true));

    Ok(())
}

/// Whether the database refused the statement. It runs in a savepoint so the test carries on.
async fn refused(query: db::Query<'_>) -> bool {
    db::transaction(async |_| query.statement().await.map(|_| ()))
        .await
        .is_err()
}
