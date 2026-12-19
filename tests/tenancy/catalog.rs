use app::models::{Category, Product, Role};
use app::testing::as_owner;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::fixtures::{category, establishment_of, product, staff, tenant};

fn new_product(category: &Category) -> serde_json::Value {
    json!({
        "category_id": category.id,
        "name": "Régab 65 cl",
        "sku": "  reg-65 ",
        "sale_price_xaf": 1000,
        "cost_price_xaf": 650,
        "destination": "bar",
        "stock_unit": "bouteille",
        "pack_size": 12,
        "doses_per_unit": 1,
        "alert_threshold": "24",
    })
}

#[laravel::test]
async fn an_owner_without_a_selected_site_is_asked_to_pick_one(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    app.get("/catalog")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Catalog/SelectEstablishment");

    Ok(())
}

#[laravel::test]
async fn the_catalog_opens_on_the_selected_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.get("/catalog")
        .acting_as(&manager)
        .await
        .assert_redirect_to(format!("/establishments/{}/products", a.establishment.id));

    app.get("/catalog")
        .acting_as(&a.owner)
        .with_session(json!({ "current_establishment_id": a.establishment.id }))
        .await
        .assert_redirect_to(format!("/establishments/{}/products", a.establishment.id));

    Ok(())
}

#[laravel::test]
async fn field_staff_cannot_open_the_catalog_admin(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.get("/catalog").acting_as(&cashier).await.assert_forbidden();
    app.get(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    app.post(format!("/establishments/{}/categories", a.establishment.id))
        .acting_as(&cashier)
        .json(json!({ "name": "Bières" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_manager_builds_the_catalog_of_their_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.post(format!("/establishments/{}/categories", a.establishment.id))
        .acting_as(&manager)
        .json(json!({ "name": "Bières", "sort_order": 1 }))
        .await
        .assert_redirect();
    let beers = as_owner(async || {
        Category::query()
            .filter(Category::name.eq("Bières"))
            .first_or_fail()
            .await
    })
    .await?;
    assert_eq!(beers.organization_id, a.organization.id);
    assert_eq!(beers.establishment_id, a.establishment.id);

    app.post(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&manager)
        .json(new_product(&beers))
        .await
        .assert_redirect();
    let regab = as_owner(async || {
        Product::query()
            .filter(Product::name.eq("Régab 65 cl"))
            .first_or_fail()
            .await
    })
    .await?;
    assert_eq!(regab.sku.as_deref(), Some("REG-65"));
    assert_eq!(regab.sale_price_xaf, 1000);
    assert_eq!(regab.pack_size, 12);
    assert_eq!(regab.stock_quantity, 0.into());

    app.get(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .component("Catalog/Index")
        .has_count("categories", 1)
        .has_count("products", 1);

    let mut edit = new_product(&beers);
    edit["sale_price_xaf"] = json!(1200);
    edit["sku"] = json!("");
    edit["is_active"] = json!(false);
    app.patch(format!("/products/{}", regab.id))
        .acting_as(&manager)
        .json(edit)
        .await
        .assert_redirect();
    let regab = as_owner(async || Product::find_or_fail(regab.id).await).await?;
    assert_eq!(regab.sale_price_xaf, 1200);
    assert_eq!(regab.sku, None);
    assert!(!regab.is_active);

    Ok(())
}

#[laravel::test]
async fn amounts_and_quantities_are_checked(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let beers = category(&a.establishment, "Bières").await?;
    let url = format!("/establishments/{}/products", a.establishment.id);

    for (field, value) in [
        ("sale_price_xaf", json!(-1)),
        ("cost_price_xaf", json!(-5)),
        ("sale_price_xaf", json!(1500.5)),
        ("pack_size", json!(0)),
        ("alert_threshold", json!("-1")),
        ("stock_unit", json!("dose")),
        ("destination", json!("terrasse")),
    ] {
        let mut input = new_product(&beers);
        input[field] = value;
        app.post(&url)
            .acting_as(&a.owner)
            .json(input)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }

    as_owner(async || {
        assert_eq!(Product::query().count().await?, 0);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_sku_is_unique_within_a_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other_site = establishment_of(&a.organization).await?;
    let beers = category(&a.establishment, "Bières").await?;
    let other_beers = category(&other_site, "Bières").await?;

    app.post(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&a.owner)
        .json(new_product(&beers))
        .await
        .assert_redirect();

    let mut same_code = new_product(&beers);
    same_code["sku"] = json!("REG-65");
    app.post(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&a.owner)
        .json(same_code)
        .await
        .assert_unprocessable()
        .assert_invalid(&["sku"]);

    // Each site keeps its own catalog and prices, so another site may reuse the code.
    let mut elsewhere = new_product(&other_beers);
    elsewhere["sale_price_xaf"] = json!(1100);
    app.post(format!("/establishments/{}/products", other_site.id))
        .acting_as(&a.owner)
        .json(elsewhere)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn a_product_never_joins_another_sites_category(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other_site = establishment_of(&a.organization).await?;
    let other_beers = category(&other_site, "Bières").await?;

    app.post(format!("/establishments/{}/products", a.establishment.id))
        .acting_as(&a.owner)
        .json(new_product(&other_beers))
        .await
        .assert_unprocessable()
        .assert_invalid(&["category_id"]);

    // The composite foreign key holds even for the table owner, which skips row level security.
    let crossed = as_owner(async || {
        create!(Product {
            organization_id: a.organization.id,
            establishment_id: a.establishment.id,
            category_id: other_beers.id,
            name: "Infiltré",
            sale_price_xaf: 1_000_i64,
            destination: app::models::Destination::Bar,
            stock_unit: "bouteille",
        })
        .await
    })
    .await;
    assert!(crossed.is_err());

    Ok(())
}

#[laravel::test]
async fn a_manager_cannot_touch_another_sites_catalog(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let sister_beers = category(&sister_site, "Bières").await?;
    let sister_product = product(&sister_beers, "Castel").await?;
    let b_beers = category(&b.establishment, "Bières").await?;
    let b_product = product(&b_beers, "Flag").await?;

    for site in [sister_site.id, b.establishment.id] {
        app.get(format!("/establishments/{site}/products"))
            .acting_as(&manager)
            .await
            .assert_not_found();
        app.post(format!("/establishments/{site}/categories"))
            .acting_as(&manager)
            .json(json!({ "name": "Piraté" }))
            .await
            .assert_not_found();
    }
    for (category, product) in [(&sister_beers, &sister_product), (&b_beers, &b_product)] {
        app.patch(format!("/categories/{}", category.id))
            .acting_as(&manager)
            .json(json!({ "name": "Piraté", "sort_order": 0 }))
            .await
            .assert_not_found();
        app.get(format!("/products/{}/edit", product.id))
            .acting_as(&manager)
            .await
            .assert_not_found();
    }

    // The owner of another organization is just as blind.
    app.patch(format!("/products/{}", sister_product.id))
        .acting_as(&b.owner)
        .json(new_product(&sister_beers))
        .await
        .assert_not_found();

    let untouched = as_owner(async || Product::find_or_fail(sister_product.id).await).await?;
    assert_eq!(untouched.name, "Castel");

    Ok(())
}

#[laravel::test]
async fn a_category_with_products_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let beers = category(&a.establishment, "Bières").await?;
    let empty = category(&a.establishment, "Cocktails").await?;
    product(&beers, "Régab").await?;

    app.delete(format!("/categories/{}", beers.id))
        .acting_as(&a.owner)
        .json(json!({}))
        .await
        .assert_unprocessable()
        .assert_invalid(&["category"]);
    app.delete(format!("/categories/{}", empty.id))
        .acting_as(&a.owner)
        .json(json!({}))
        .await
        .assert_redirect();

    as_owner(async || {
        assert!(Category::find(beers.id).await?.is_some());
        assert!(Category::find(empty.id).await?.is_none());
        Ok(())
    })
    .await
}

#[laravel::test]
async fn category_names_are_unique_within_a_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    category(&a.establishment, "Bières").await?;

    app.post(format!("/establishments/{}/categories", a.establishment.id))
        .acting_as(&a.owner)
        .json(json!({ "name": "Bières" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);

    Ok(())
}
