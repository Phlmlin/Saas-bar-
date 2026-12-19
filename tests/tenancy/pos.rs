use app::actions::tenancy;
use app::models::{
    Category, Destination, Establishment, Order, OrderItem, OrderStatus, OrganizationStatus, Payment, PaymentMethod,
    Product, Role, Shift, ShiftStatus, StockMovement, StockMovementType, Table, TableStatus, User,
};
use app::testing::as_owner;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::{self, Uuid};
use laravel::testing::prelude::*;

use crate::fixtures::{category, product, staff, tenant, tenant_with_status};

pub(crate) struct Bar {
    pub(crate) establishment: Establishment,
    pub(crate) cashier: User,
    pub(crate) server: User,
    pub(crate) regab: Product,
    pub(crate) brochette: Product,
    pub(crate) shift: Shift,
    pub(crate) table: Table,
}

/// A site with its till open, two products on the menu and a table.
pub(crate) async fn bar(establishment: Establishment) -> laravel::Result<Bar> {
    let cashier = staff(&establishment, Role::Cashier).await?;
    let server = staff(&establishment, Role::Server).await?;
    let drinks = category(&establishment, "Bières").await?;
    let regab = product(&drinks, "Régab").await?;
    let grill = category(&establishment, "Grillades").await?;
    let brochette = priced(&grill, "Brochette", 2_000, Destination::Kitchen).await?;
    let (site, cashier_id) = (establishment.clone(), cashier.id);
    let shift = as_owner(async || {
        create!(Shift {
            organization_id: site.organization_id,
            establishment_id: site.id,
            user_id: cashier_id,
            opening_float_xaf: 10_000_i64,
        })
        .await
    })
    .await?;
    let table = as_owner(async || {
        create!(Table {
            organization_id: site.organization_id,
            establishment_id: site.id,
            name: "Table 1",
            zone: "Salle",
        })
        .await
    })
    .await?;

    Ok(Bar {
        establishment,
        cashier,
        server,
        regab,
        brochette,
        shift,
        table,
    })
}

pub(crate) async fn priced(
    category: &Category,
    name: &str,
    price: i64,
    destination: Destination,
) -> laravel::Result<Product> {
    as_owner(async || {
        create!(Product {
            organization_id: category.organization_id,
            establishment_id: category.establishment_id,
            category_id: category.id,
            name,
            sale_price_xaf: price,
            destination,
            stock_unit: "plat",
        })
        .await
    })
    .await
}

fn new_order(key: Uuid, table: Option<&Table>, lines: serde_json::Value) -> serde_json::Value {
    json!({ "offline_client_id": key, "table_id": table.map(|table| table.id), "lines": lines })
}

pub(crate) async fn orders_of(establishment: &Establishment) -> laravel::Result<Vec<Order>> {
    let id = establishment.id;
    as_owner(async || {
        Order::query()
            .filter(Order::establishment_id.eq(id))
            .order_by(Order::id.asc())
            .get()
            .await
    })
    .await
}

pub(crate) async fn items_of(order: &Order) -> laravel::Result<Vec<OrderItem>> {
    let id = order.id;
    as_owner(async || {
        OrderItem::query()
            .filter(OrderItem::order_id.eq(id))
            .order_by(OrderItem::id.asc())
            .get()
            .await
    })
    .await
}

async fn payments_of(order: &Order) -> laravel::Result<Vec<Payment>> {
    let id = order.id;
    as_owner(async || {
        Payment::query()
            .filter(Payment::order_id.eq(id))
            .order_by(Payment::id.asc())
            .get()
            .await
    })
    .await
}

pub(crate) async fn reload<T: Clone>(work: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T> {
    as_owner(work).await
}

async fn sales_of(product: &Product) -> laravel::Result<Vec<StockMovement>> {
    let id = product.id;
    as_owner(async || {
        StockMovement::query()
            .filter(StockMovement::product_id.eq(id))
            .filter(StockMovement::kind.eq(StockMovementType::Sale))
            .get()
            .await
    })
    .await
}

async fn refused(query: db::Query<'_>) -> bool {
    db::transaction(async |_| query.statement().await.map(|_| ()))
        .await
        .is_err()
}

/// Takes a first round of two Régab and one brochette at the table, as the server.
pub(crate) async fn first_round(app: &Application, b: &Bar) -> laravel::Result<Order> {
    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            Some(&b.table),
            json!([
                { "product_id": b.regab.id, "quantity": 2 },
                { "product_id": b.brochette.id, "quantity": 1 },
            ]),
        ))
        .await
        .assert_redirect();

    Ok(orders_of(&b.establishment).await?.remove(0))
}

#[laravel::test]
async fn a_server_sends_a_round_priced_by_the_catalog(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;

    let response = app
        .post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            Some(&b.table),
            // A price sent by the till is ignored: the catalog prices every line.
            json!([
                { "product_id": b.regab.id, "quantity": 2, "unit_price_xaf": 1 },
                { "product_id": b.brochette.id, "quantity": 1 },
            ]),
        ))
        .await;
    let order = orders_of(&b.establishment).await?.remove(0);
    response.assert_redirect_to(format!("/pos?order={}", order.id));

    assert_eq!(order.status, OrderStatus::Sent);
    assert_eq!(order.order_number, "001");
    assert_eq!(order.shift_id, b.shift.id);
    assert_eq!(order.server_id, b.server.id);
    assert_eq!(order.table_id, Some(b.table.id));
    assert_eq!(order.subtotal_xaf, 5_000);
    assert_eq!(order.total_xaf, 5_000);
    let items = items_of(&order).await?;
    assert_eq!(items.len(), 2);
    assert_eq!((items[0].unit_price_xaf, items[0].total_xaf), (1_500, 3_000));

    let table_id = b.table.id;
    let table = reload(async || Table::find_or_fail(table_id).await).await?;
    assert_eq!(table.status, TableStatus::Occupied);
    let sales = sales_of(&b.regab).await?;
    assert_eq!(sales.len(), 1);
    assert_eq!(sales[0].quantity_delta, Decimal::from(-2));
    assert_eq!(sales[0].user_id, b.server.id);

    Ok(())
}

#[laravel::test]
async fn a_bill_sent_twice_is_sold_once(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let body = new_order(str::uuid(), None, json!([{ "product_id": b.regab.id, "quantity": 3 }]));
    let url = format!("/establishments/{}/orders", b.establishment.id);

    let (first, second) = tokio::join!(
        app.post(&url).acting_as(&b.server).json(body.clone()),
        app.post(&url).acting_as(&b.server).json(body.clone()),
    );
    first.assert_redirect();
    second.assert_redirect();
    app.post(&url).acting_as(&b.server).json(body).await.assert_redirect();

    let orders = orders_of(&b.establishment).await?;
    assert_eq!(orders.len(), 1);
    assert_eq!(items_of(&orders[0]).await?.len(), 1);
    assert_eq!(sales_of(&b.regab).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn no_sale_while_the_till_is_closed(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let server = staff(&a.establishment, Role::Server).await?;
    let regab = product(&category(&a.establishment, "Bières").await?, "Régab").await?;

    app.post(format!("/establishments/{}/orders", a.establishment.id))
        .acting_as(&server)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_invalid(&["lines"]);
    assert!(orders_of(&a.establishment).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_refused_line_leaves_nothing_behind(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let foreign = product(&category(&other.establishment, "Bières").await?, "Castel").await?;
    let url = format!("/establishments/{}/orders", b.establishment.id);

    app.post(&url)
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": b.regab.id, "quantity": 1 }, { "product_id": foreign.id, "quantity": 1 }]),
        ))
        .await
        .assert_invalid(&["lines"]);
    for quantity in [json!(0), json!(101), json!(1.5)] {
        app.post(&url)
            .acting_as(&b.server)
            .json(new_order(
                str::uuid(),
                None,
                json!([{ "product_id": b.regab.id, "quantity": quantity }]),
            ))
            .await
            .assert_status(422);
    }
    app.post(&url)
        .acting_as(&b.server)
        .json(new_order(str::uuid(), None, json!([])))
        .await
        .assert_status(422);

    assert!(orders_of(&b.establishment).await?.is_empty());
    assert!(sales_of(&b.regab).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_table_carries_one_bill_at_a_time(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;

    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.cashier)
        .json(new_order(
            str::uuid(),
            Some(&b.table),
            json!([{ "product_id": b.regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_invalid(&["table_id"]);
    assert_eq!(orders_of(&b.establishment).await?.len(), 1);

    // The database holds the rule too.
    let (organization_id, establishment_id, shift_id, table_id, server_id) = (
        order.organization_id,
        order.establishment_id,
        order.shift_id,
        b.table.id,
        b.server.id,
    );
    let key = str::uuid();
    let duplicated = as_owner(async || {
        Ok(refused(db::query!(
            "INSERT INTO orders (organization_id, establishment_id, shift_id, table_id, server_id,
                order_number, status, offline_client_id)
             VALUES ({organization_id}, {establishment_id}, {shift_id}, {table_id}, {server_id},
                '999', 'sent', {key})"
        ))
        .await)
    })
    .await?;
    assert!(duplicated);

    Ok(())
}

#[laravel::test]
async fn a_new_round_is_added_once(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let round = json!({ "known_items": 2, "lines": [{ "product_id": b.regab.id, "quantity": 1 }] });

    app.post(format!("/orders/{}/items", order.id))
        .acting_as(&b.cashier)
        .json(round.clone())
        .await
        .assert_redirect_to(format!("/pos?order={}", order.id));
    // The same tap again sees a ticket of three lines, not the two it was built on.
    app.post(format!("/orders/{}/items", order.id))
        .acting_as(&b.cashier)
        .json(round)
        .await
        .assert_invalid(&["lines"]);

    assert_eq!(items_of(&order).await?.len(), 3);
    let order_id = order.id;
    let order = reload(async || Order::find_or_fail(order_id).await).await?;
    assert_eq!(order.total_xaf, 6_500);
    assert_eq!(sales_of(&b.regab).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_bill_is_paid_once_and_fills_the_till(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/payments", order.id);

    for refused_payment in [
        json!([{ "method": "cash", "amount_xaf": 4_000 }]),
        json!([{ "method": "cash", "amount_xaf": 2_000 }, { "method": "cash", "amount_xaf": 3_000 }]),
        json!([{ "method": "tab", "amount_xaf": 5_000 }]),
        json!([{ "method": "cheque", "amount_xaf": 5_000 }]),
        json!([{ "method": "cash", "amount_xaf": 2_500.5 }, { "method": "card", "amount_xaf": 2_499.5 }]),
        json!([
            { "method": "cash", "amount_xaf": 1_000 },
            { "method": "card", "amount_xaf": 2_000 },
            { "method": "moov_money", "amount_xaf": 2_000 },
        ]),
    ] {
        app.post(&url)
            .acting_as(&b.cashier)
            .json(json!({ "payments": refused_payment }))
            .await
            .assert_status(422);
    }
    assert!(payments_of(&order).await?.is_empty());

    let split = json!({ "payments": [
        { "method": "cash", "amount_xaf": 3_000 },
        { "method": "airtel_money", "amount_xaf": 2_000, "reference": " am-77 " },
    ] });
    app.post(&url)
        .acting_as(&b.cashier)
        .json(split.clone())
        .await
        .assert_redirect_to("/pos");
    app.post(&url)
        .acting_as(&b.cashier)
        .json(split)
        .await
        .assert_invalid_messages(&[("payments", "Cette commande est déjà encaissée.")]);

    let payments = payments_of(&order).await?;
    assert_eq!(payments.len(), 2);
    assert_eq!(payments[0].method, PaymentMethod::Cash);
    assert_eq!(payments[0].shift_id, b.shift.id);
    assert_eq!(payments[1].reference.as_deref(), Some("am-77"));
    let order_id = order.id;
    assert_eq!(
        reload(async || Order::find_or_fail(order_id).await).await?.status,
        OrderStatus::Paid
    );
    let table_id = b.table.id;
    assert_eq!(
        reload(async || Table::find_or_fail(table_id).await).await?.status,
        TableStatus::Free
    );

    // The blind closing now expects the float plus the cash, and the mobile money apart.
    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 13_000, "declared_mobile_money_xaf": 2_000, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();
    let shift_id = b.shift.id;
    let shift = reload(async || Shift::find_or_fail(shift_id).await).await?;
    assert_eq!(shift.status, ShiftStatus::Closed);
    assert_eq!(shift.expected_cash_xaf, Some(13_000));
    assert_eq!(shift.expected_mobile_money_xaf, Some(2_000));
    assert_eq!(shift.discrepancy_xaf, Some(0));

    // Recorded payments are never changed.
    let id = payments[0].id;
    tenancy::set_context(Some(&b.cashier)).await?;
    assert!(refused(db::query!("UPDATE payments SET amount_xaf = 1 WHERE id = {id}")).await);
    assert!(refused(db::query!("DELETE FROM payments WHERE id = {id}")).await);
    as_owner(async || {
        assert!(refused(db::query!("UPDATE payments SET amount_xaf = 1 WHERE id = {id}")).await);
        Ok(())
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn the_bill_request_turns_the_table_amber(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;

    app.post(format!("/orders/{}/bill-request", order.id))
        .acting_as(&b.server)
        .json(json!({}))
        .await
        .assert_redirect();
    let table_id = b.table.id;
    assert_eq!(
        reload(async || Table::find_or_fail(table_id).await).await?.status,
        TableStatus::BillRequested
    );

    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": b.regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_redirect();
    let counter = orders_of(&b.establishment).await?.remove(1);
    app.post(format!("/orders/{}/bill-request", counter.id))
        .acting_as(&b.server)
        .json(json!({}))
        .await
        .assert_invalid(&["order"]);

    Ok(())
}

#[laravel::test]
async fn glasses_are_stocked_and_sold_one_by_one(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let spirits = category(&b.establishment, "Alcools").await?;
    let whisky = as_owner(async || {
        create!(Product {
            organization_id: spirits.organization_id,
            establishment_id: spirits.establishment_id,
            category_id: spirits.id,
            name: "Whisky au verre",
            sale_price_xaf: 2_500_i64,
            destination: Destination::Bar,
            stock_unit: "verre",
            doses_per_unit: 14,
        })
        .await
    })
    .await?;
    let manager = staff(&b.establishment, Role::Manager).await?;

    // Two bottles received are 28 glasses.
    app.post(format!("/establishments/{}/purchases", b.establishment.id))
        .acting_as(&manager)
        .json(json!({ "product_id": whisky.id, "packs": 2 }))
        .await
        .assert_redirect();
    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": whisky.id, "quantity": 3 }]),
        ))
        .await
        .assert_redirect();

    let id = whisky.id;
    let stocked = reload(async || Product::find_or_fail(id).await).await?;
    assert_eq!(stocked.stock_quantity, Decimal::from(25));

    Ok(())
}

#[laravel::test]
async fn the_till_screen_shows_prices_not_costs(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;

    app.get(format!("/pos?table={}", b.table.id))
        .acting_as(&b.server)
        .await
        .assert_inertia()
        .component("Pos/Show")
        .has_count("products", 2)
        .missing("products.0.cost_price_xaf")
        .missing("products.0.stock_quantity")
        .has_count("orders", 1)
        .equals("ticket.id", order.id)
        .has_count("ticket.lines", 2)
        .equals("till_open", true)
        .has("new_order_key");

    Ok(())
}

#[laravel::test]
async fn only_the_floor_staff_take_and_cash_orders(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let stranger = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/establishments/{}/orders", b.establishment.id);

    for role in [Role::Bar, Role::Kitchen] {
        let member = staff(&b.establishment, role).await?;
        app.post(&url)
            .acting_as(&member)
            .json(new_order(
                str::uuid(),
                None,
                json!([{ "product_id": b.regab.id, "quantity": 1 }]),
            ))
            .await
            .assert_forbidden();
        app.post(format!("/orders/{}/payments", order.id))
            .acting_as(&member)
            .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 5_000 }] }))
            .await
            .assert_forbidden();
        app.get("/pos").acting_as(&member).await.assert_forbidden();
    }
    app.post(&url)
        .acting_as(&a.owner)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": b.regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_forbidden();

    let outsider = staff(&stranger.establishment, Role::Cashier).await?;
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&outsider)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 5_000 }] }))
        .await
        .assert_not_found();
    app.post(&url)
        .acting_as(&outsider)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": b.regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_not_found();

    assert!(payments_of(&order).await?.is_empty());
    assert_eq!(orders_of(&b.establishment).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_read_only_account_takes_no_order(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let b = bar(a.establishment.clone()).await?;

    app.post(format!("/establishments/{}/orders", b.establishment.id))
        .acting_as(&b.server)
        .json(new_order(
            str::uuid(),
            None,
            json!([{ "product_id": b.regab.id, "quantity": 1 }]),
        ))
        .await
        .assert_forbidden();
    assert!(orders_of(&b.establishment).await?.is_empty());

    Ok(())
}
