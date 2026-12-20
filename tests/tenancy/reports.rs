use app::actions::reports;
use app::models::{CustomerTab, Role};
use app::testing::as_owner;
use laravel::hash;
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};
use crate::pos::{bar, first_round, orders_of};

const PIN: &str = "4826";

/// One bill paid cash after a discount, one put on a tab, part of it paid back, then a closing
/// short by 500 FCFA: the report and its export add them up the same way.
#[laravel::test]
async fn the_report_sums_the_tills_of_the_period(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let mut manager = staff(&b.establishment, Role::Manager).await?;
    let pin_hash = hash::make(PIN).await?;
    as_owner(async || {
        update!(manager {
            pin_hash: Some(pin_hash)
        })
        .await
    })
    .await?;
    let site = b.establishment.clone();
    let tab = as_owner(async || {
        create!(CustomerTab {
            organization_id: site.organization_id,
            establishment_id: site.id,
            customer_name: "Paul Mba",
            credit_limit_xaf: 50_000_i64,
        })
        .await
    })
    .await?;

    let first = first_round(&app, &b).await?;
    app.put(format!("/orders/{}/discount", first.id))
        .acting_as(&b.cashier)
        .json(json!({ "discount_xaf": 500, "reason": "Client fidèle", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_redirect();
    app.post(format!("/orders/{}/payments", first.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 4_500 }] }))
        .await
        .assert_redirect();
    first_round(&app, &b).await?;
    let second = orders_of(&b.establishment).await?.pop().unwrap();
    app.post(format!("/orders/{}/payments", second.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [
            { "method": "tab", "amount_xaf": 3_000, "customer_tab_id": tab.id },
            { "method": "moov_money", "amount_xaf": 2_000 },
        ] }))
        .await
        .assert_redirect();
    app.post(format!("/customer-tabs/{}/repayments", tab.id))
        .acting_as(&b.cashier)
        .json(json!({ "idempotency_key": str::uuid(), "payment_method": "cash", "amount_xaf": 1_000 }))
        .await
        .assert_redirect();
    // Float 10 000 + 4 500 + 1 000 cash expected; 500 missing.
    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 15_000, "declared_mobile_money_xaf": 2_000, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();

    let today = reports::today()?.to_string();
    app.get("/reports")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Reports/Show")
        .equals("to", today.clone())
        .equals("totals.tickets", 2)
        .equals("totals.cash_xaf", 4_500)
        .equals("totals.mobile_money_xaf", 2_000)
        .equals("totals.tab_xaf", 3_000)
        .equals("totals.sales_xaf", 9_500)
        .equals("totals.repayments_xaf", 1_000)
        .equals("totals.received_xaf", 7_500)
        .equals("totals.discounts_xaf", 500)
        .equals("totals.discrepancy_xaf", -500)
        .equals("totals.closings", 1)
        .has_count("days", 1)
        .equals("days.0.label", today.clone());
    app.get("/reports")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("totals.sales_xaf", 9_500);
    // Another organization sees nothing of it.
    app.get("/reports")
        .acting_as(&other.owner)
        .await
        .assert_inertia()
        .equals("totals.sales_xaf", 0)
        .has_count("days", 0);

    let export = app
        .get(format!("/report-export?from={today}&to={today}"))
        .acting_as(&a.owner)
        .await;
    export
        .assert_ok()
        .assert_download(&format!("bilan-{today}-au-{today}.csv"));
    let csv = export.text();
    let rows: Vec<&str> = csv.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(rows.len(), 3);
    assert!(rows[0].starts_with("Date;Établissement;Tickets;Espèces"));
    assert_eq!(
        rows[1],
        format!(
            "{today};{};2;4500;2000;0;3000;9500;1000;7500;500;-500;1",
            b.establishment.name
        )
    );
    assert_eq!(rows[2], "Total;;2;4500;2000;0;3000;9500;1000;7500;500;-500;1");

    Ok(())
}

#[laravel::test]
async fn reports_are_for_the_owner_and_the_managers(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let second_site = establishment_of(&a.organization).await?;
    let manager = staff(&second_site, Role::Manager).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.get("/reports").acting_as(&cashier).await.assert_forbidden();
    app.get("/report-export").acting_as(&cashier).await.assert_forbidden();
    // The owner sees every site; a manager only theirs.
    app.get("/reports")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .has_count("sites", 2);
    app.get("/reports")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("sites", 1);

    // A period is kept within today and a year, whatever the address says.
    let today = reports::today()?;
    app.get("/reports?from=2000-01-01&to=2999-01-01")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("to", today.to_string())
        .equals("from", today.checked_sub(365.days())?.to_string());

    Ok(())
}

#[laravel::test]
async fn top_products_rank_paid_items_and_skip_cancellations(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let mut manager = staff(&b.establishment, Role::Manager).await?;
    let pin_hash = hash::make(PIN).await?;
    as_owner(async || {
        update!(manager {
            pin_hash: Some(pin_hash)
        })
        .await
    })
    .await?;

    // First order: 2 × Régab (3 000) paid, 1 × Brochette cancelled.
    let order = first_round(&app, &b).await?;
    let items = as_owner(async || {
        app::models::OrderItem::query()
            .filter(app::models::OrderItem::order_id.eq(order.id))
            .order_by(app::models::OrderItem::id.asc())
            .get()
            .await
    })
    .await?;
    app.post(format!("/orders/{}/item-cancellations", order.id))
        .acting_as(&b.cashier)
        .json(json!({
            "item_id": items[1].id,
            "reason": "Erreur",
            "approver_id": manager.id,
            "pin": PIN,
        }))
        .await
        .assert_redirect();
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 3_000 }] }))
        .await
        .assert_redirect();

    // Second order: 2 × Brochette (4 000) paid — should rank above Régab (3 000).
    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.cashier)
        .json(json!({
            "offline_client_id": str::uuid(),
            "lines": [{ "product_id": b.brochette.id, "quantity": 2 }],
        }))
        .await
        .assert_redirect();
    let second = orders_of(&b.establishment).await?.pop().unwrap();
    app.post(format!("/orders/{}/payments", second.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 4_000 }] }))
        .await
        .assert_redirect();

    app.get("/reports")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .has_count("top_products", 2)
        .equals("top_products.0.name", b.brochette.name.clone())
        .equals("top_products.0.quantity", 2)
        .equals("top_products.0.revenue_xaf", 4_000)
        .equals("top_products.1.name", b.regab.name.clone())
        .equals("top_products.1.quantity", 2)
        .equals("top_products.1.revenue_xaf", 3_000);

    app.get("/reports")
        .acting_as(&other.owner)
        .await
        .assert_inertia()
        .has_count("top_products", 0);

    Ok(())
}
