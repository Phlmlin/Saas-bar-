use app::events::ServiceUpdated;
use app::models::{Order, OrderStatus, OrganizationStatus, PrepStatus, Role};
use app::routes::channels::follows_service;
use app::testing::as_owner;
use laravel::broadcast;
use laravel::model::update;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant};
use crate::pos::{Bar, bar, first_round, items_of, orders_of, reload};

/// The status of the order's line for `product_id`, as the database holds it.
async fn step_of(order: &Order, product_id: i64) -> laravel::Result<PrepStatus> {
    let item = items_of(order)
        .await?
        .into_iter()
        .find(|item| item.product_id == product_id)
        .expect("the round holds this product");

    Ok(item.prep_status)
}

async fn tap(app: &Application, b: &Bar, order: &Order, role: Role, station: &str, from: &str) -> laravel::Result<()> {
    let member = staff(&b.establishment, role).await?;
    app.post(format!("/orders/{}/preparation", order.id))
        .acting_as(&member)
        .json(json!({ "station": station, "from": from }))
        .await
        .assert_redirect_to(format!("/preparation?station={station}"));

    Ok(())
}

#[laravel::test]
async fn each_station_sees_its_own_lines_without_prices(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;

    let cook = staff(&b.establishment, Role::Kitchen).await?;
    app.get("/preparation")
        .acting_as(&cook)
        .await
        .assert_inertia()
        .component("Preparation/Show")
        .equals("station", "kitchen")
        .has_count("stations", 1)
        .has_count("tickets", 1)
        .equals("tickets.0.order_id", order.id)
        .equals("tickets.0.order_number", "001")
        .equals("tickets.0.table", "Table 1")
        .equals("tickets.0.status", "pending")
        .has_count("tickets.0.lines", 1)
        .equals("tickets.0.lines.0.name", "Brochette")
        .missing("tickets.0.total_xaf")
        .missing("tickets.0.lines.0.unit_price_xaf");

    // A bartender asking for the kitchen screen still gets the bar's.
    let bartender = staff(&b.establishment, Role::Bar).await?;
    app.get("/preparation?station=kitchen")
        .acting_as(&bartender)
        .await
        .assert_inertia()
        .equals("station", "bar")
        .has_count("tickets.0.lines", 1)
        .equals("tickets.0.lines.0.name", "Régab")
        .equals("tickets.0.lines.0.quantity", 2);

    let manager = staff(&b.establishment, Role::Manager).await?;
    app.get("/preparation?station=kitchen")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("station", "kitchen")
        .has_count("stations", 2);

    Ok(())
}

#[laravel::test]
async fn a_tap_moves_a_card_one_step_and_a_repeat_changes_nothing(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let broadcasts = broadcast::fake();

    tap(&app, &b, &order, Role::Kitchen, "kitchen", "pending").await?;
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Preparing);
    assert_eq!(step_of(&order, b.regab.id).await?, PrepStatus::Pending);

    // The same tap again, or a colleague's on the same card, does not skip a step.
    tap(&app, &b, &order, Role::Kitchen, "kitchen", "pending").await?;
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Preparing);

    let channel = format!("private-establishments.{}.service", b.establishment.id);
    broadcasts.assert_broadcasted_times::<ServiceUpdated>(1);
    broadcasts.assert_broadcasted_where::<ServiceUpdated>(|event| {
        event.channels == [channel.clone()] && event.payload == json!({ "establishment_id": b.establishment.id })
    });

    Ok(())
}

#[laravel::test]
async fn the_bill_follows_the_bar_and_the_kitchen(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let order_id = order.id;
    let status = async || reload(async || Ok(Order::find_or_fail(order_id).await?.status)).await;

    tap(&app, &b, &order, Role::Kitchen, "kitchen", "pending").await?;
    tap(&app, &b, &order, Role::Kitchen, "kitchen", "preparing").await?;
    assert_eq!(status().await?, OrderStatus::Sent);

    tap(&app, &b, &order, Role::Bar, "bar", "pending").await?;
    tap(&app, &b, &order, Role::Bar, "bar", "preparing").await?;
    assert_eq!(status().await?, OrderStatus::Ready);

    tap(&app, &b, &order, Role::Bar, "bar", "ready").await?;
    tap(&app, &b, &order, Role::Kitchen, "kitchen", "ready").await?;
    assert_eq!(status().await?, OrderStatus::Served);

    let cook = staff(&b.establishment, Role::Kitchen).await?;
    app.get("/preparation")
        .acting_as(&cook)
        .await
        .assert_inertia()
        .has_count("tickets", 0);

    // A new round sends the bill back to the bar.
    app.post(format!("/orders/{}/items", order.id))
        .acting_as(&b.server)
        .json(json!({ "known_items": 2, "lines": [{ "product_id": b.regab.id, "quantity": 1 }] }))
        .await
        .assert_redirect();
    assert_eq!(status().await?, OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn a_paid_bill_stays_paid_while_the_kitchen_finishes(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 5_000 }] }))
        .await
        .assert_redirect();

    tap(&app, &b, &order, Role::Kitchen, "kitchen", "pending").await?;
    let order = orders_of(&b.establishment).await?.remove(0);
    assert_eq!(order.status, OrderStatus::Paid);
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Preparing);

    Ok(())
}

#[laravel::test]
async fn only_the_bar_the_kitchen_and_the_manager_prepare(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let stranger = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/preparation", order.id);
    let kitchen_tap = json!({ "station": "kitchen", "from": "pending" });

    let bartender = staff(&b.establishment, Role::Bar).await?;
    app.post(&url)
        .acting_as(&bartender)
        .json(kitchen_tap.clone())
        .await
        .assert_forbidden();
    for member in [b.server.clone(), b.cashier.clone()] {
        app.post(&url)
            .acting_as(&member)
            .json(kitchen_tap.clone())
            .await
            .assert_forbidden();
        app.get("/preparation").acting_as(&member).await.assert_forbidden();
    }
    app.get("/preparation").acting_as(&a.owner).await.assert_forbidden();

    let outsider = staff(&stranger.establishment, Role::Kitchen).await?;
    app.post(&url)
        .acting_as(&outsider)
        .json(kitchen_tap.clone())
        .await
        .assert_not_found();
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Pending);

    let manager = staff(&b.establishment, Role::Manager).await?;
    app.post(&url)
        .acting_as(&manager)
        .json(kitchen_tap)
        .await
        .assert_redirect();
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Preparing);

    Ok(())
}

#[laravel::test]
async fn a_read_only_account_cannot_move_a_card(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let mut organization = a.organization.clone();
    as_owner(async || {
        update!(organization {
            status: OrganizationStatus::ReadOnly
        })
        .await
    })
    .await?;

    let cook = staff(&b.establishment, Role::Kitchen).await?;
    app.post(format!("/orders/{}/preparation", order.id))
        .acting_as(&cook)
        .json(json!({ "station": "kitchen", "from": "pending" }))
        .await
        .assert_forbidden();
    assert_eq!(step_of(&order, b.brochette.id).await?, PrepStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn only_the_site_staff_follow_its_service(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let stranger = tenant().await?;
    let site = a.establishment.id;

    for role in [Role::Manager, Role::Cashier, Role::Server, Role::Bar, Role::Kitchen] {
        assert!(follows_service(&staff(&a.establishment, role).await?, site));
        assert!(!follows_service(&staff(&stranger.establishment, role).await?, site));
    }
    assert!(!follows_service(&a.owner, site));

    let mut gone = staff(&a.establishment, Role::Kitchen).await?;
    gone.is_active = false;
    assert!(!follows_service(&gone, site));

    Ok(())
}
