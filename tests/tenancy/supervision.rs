use app::events::SupervisionUpdated;
use app::models::{AuditLog, Role, User};
use app::routes::channels::supervises;
use app::testing::as_owner;
use laravel::broadcast;
use laravel::hash;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::str;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant};
use crate::pos::{bar, first_round, orders_of};

const PIN: &str = "4826";

async fn alerts_of(establishment_id: i64, action: &str) -> laravel::Result<Vec<AuditLog>> {
    let action = action.to_owned();
    as_owner(async || {
        AuditLog::query()
            .filter(AuditLog::establishment_id.eq(establishment_id))
            .filter(AuditLog::action.eq(action))
            .get()
            .await
    })
    .await
}

async fn manager_with_pin(establishment: &app::models::Establishment) -> laravel::Result<User> {
    let mut manager = staff(establishment, Role::Manager).await?;
    let pin_hash = hash::make(PIN).await?;
    as_owner(async || {
        update!(manager {
            pin_hash: Some(pin_hash)
        })
        .await
    })
    .await?;

    Ok(manager)
}

#[laravel::test]
async fn the_dashboard_adds_up_the_day_for_the_owner_only(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("indicators.revenue_today_xaf", 0)
        .equals("indicators.open_orders", 1)
        .has_count("alerts", 0);

    let broadcasts = broadcast::fake();
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "airtel_money", "amount_xaf": 5_000, "reference": "AM1" }] }))
        .await
        .assert_redirect();
    let channel = format!("private-organizations.{}.supervision", a.organization.id);
    broadcasts.assert_broadcasted_where::<SupervisionUpdated>(|event| {
        event.channels == [channel.clone()] && event.payload == json!({ "organization_id": a.organization.id })
    });

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("indicators.revenue_today_xaf", 5_000)
        .equals("indicators.open_orders", 0)
        .has_count("overview.daily_sales", 7)
        .equals("overview.payment_today.airtel_money_xaf", 5_000)
        .equals("overview.payment_7d.airtel_money_xaf", 5_000)
        .equals("overview.open_shifts", 1)
        .equals("overview.total_sites", 1)
        .has_count("overview.top_products", 2);
    app.get("/dashboard")
        .acting_as(&other.owner)
        .await
        .assert_inertia()
        .equals("indicators.revenue_today_xaf", 0)
        .equals("overview.payment_7d.airtel_money_xaf", 0)
        .has_count("overview.top_products", 0);
    app.get("/dashboard").acting_as(&b.cashier).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_third_cancellation_by_the_same_person_raises_one_alert(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = manager_with_pin(&b.establishment).await?;

    for _ in 0..4 {
        first_round(&app, &b).await?;
        let order = orders_of(&b.establishment).await?.pop().expect("the new bill");
        app.post(format!("/orders/{}/cancellation", order.id))
            .acting_as(&b.server)
            .json(json!({ "reason": "Erreur", "approver_id": manager.id, "pin": PIN }))
            .await
            .assert_redirect();
    }
    // The table is freed each time, so the same server could take four bills.
    let alerts = alerts_of(b.establishment.id, "cancellations.repeated").await?;
    assert_eq!(alerts.len(), 1);
    assert_eq!((alerts[0].user_id, alerts[0].entity_id), (b.server.id, b.server.id));

    app.get("/dashboard")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .equals("indicators.alerts_today", 1)
        .equals("alerts.0.action", "cancellations.repeated");

    Ok(())
}

#[laravel::test]
async fn a_sale_that_reaches_the_threshold_raises_one_alert(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let mut regab = b.regab.clone();
    as_owner(async || {
        update!(regab {
            stock_quantity: Decimal::from(5),
            alert_threshold: Decimal::from(3),
        })
        .await
    })
    .await?;

    // Two Régab out of five: the stock reaches its threshold of three.
    first_round(&app, &b).await?;
    assert_eq!(alerts_of(b.establishment.id, "stock.critical").await?.len(), 1);

    // Already under the threshold: no new alert at the counter.
    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.cashier)
        .json(json!({
            "offline_client_id": str::uuid(),
            "table_id": null,
            "lines": [{ "product_id": b.regab.id, "quantity": 1 }],
        }))
        .await
        .assert_redirect();
    let alerts = alerts_of(b.establishment.id, "stock.critical").await?;
    assert_eq!(alerts.len(), 1);
    assert_eq!(alerts[0].entity_id, b.regab.id);
    // The brochette has no threshold and never alerts.
    assert!(alerts.iter().all(|alert| alert.entity_id != b.brochette.id));

    Ok(())
}

#[laravel::test]
async fn a_till_gap_shows_on_the_dashboard(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = staff(&b.establishment, Role::Manager).await?;

    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 8_500, "declared_mobile_money_xaf": 0, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();

    for viewer in [&a.owner, &manager] {
        app.get("/dashboard")
            .acting_as(viewer)
            .await
            .assert_inertia()
            .equals("indicators.closings_today", 1)
            .equals("indicators.discrepancy_today_xaf", -1_500)
            .equals("alerts.0.action", "shift.discrepancy")
            .equals("alerts.0.amount_xaf", -1_500);
    }

    Ok(())
}

#[laravel::test]
async fn only_the_owners_and_managers_follow_the_supervision(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let organization = a.organization.id;

    assert!(supervises(&a.owner, organization));
    assert!(supervises(&staff(&a.establishment, Role::Manager).await?, organization));
    assert!(!supervises(
        &staff(&a.establishment, Role::Cashier).await?,
        organization
    ));
    assert!(!supervises(&other.owner, organization));

    Ok(())
}
