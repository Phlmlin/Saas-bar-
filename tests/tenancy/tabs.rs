use app::models::{
    AuditLog, CustomerTab, Order, OrderStatus, Payment, PaymentMethod, Role, Shift, TabTransaction, TabTransactionType,
};
use app::testing::as_owner;
use laravel::db;
use laravel::hash;
use laravel::model::{create, update};
use laravel::str;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};
use crate::pos::{Bar, bar, first_round, reload};

const PIN: &str = "4826";

async fn open_tab(b: &Bar, name: &str, limit: i64) -> laravel::Result<CustomerTab> {
    let site = b.establishment.clone();
    as_owner(async || {
        create!(CustomerTab {
            organization_id: site.organization_id,
            establishment_id: site.id,
            customer_name: name,
            credit_limit_xaf: limit,
        })
        .await
    })
    .await
}

async fn tab_of(tab: &CustomerTab) -> laravel::Result<CustomerTab> {
    let id = tab.id;
    reload(async || CustomerTab::find_or_fail(id).await).await
}

async fn lines_of(tab: &CustomerTab) -> laravel::Result<Vec<TabTransaction>> {
    let id = tab.id;
    reload(async || {
        TabTransaction::query()
            .filter(TabTransaction::customer_tab_id.eq(id))
            .order_by(TabTransaction::id.asc())
            .get()
            .await
    })
    .await
}

async fn actions_of(establishment_id: i64) -> laravel::Result<Vec<String>> {
    reload(async || {
        Ok(AuditLog::query()
            .filter(AuditLog::establishment_id.eq(establishment_id))
            .order_by(AuditLog::id.asc())
            .get()
            .await?
            .into_iter()
            .map(|log| log.action)
            .collect())
    })
    .await
}

/// Run as the schema owner, which RLS does not filter, so only triggers and constraints refuse.
async fn refused(query: db::Query<'_>) -> laravel::Result<bool> {
    as_owner(async || {
        Ok(db::transaction(async |_| query.statement().await.map(|_| ()))
            .await
            .is_err())
    })
    .await
}

fn repayment(method: &str, amount: i64) -> serde_json::Value {
    json!({ "idempotency_key": str::uuid(), "payment_method": method, "amount_xaf": amount })
}

fn on_tab(tab: &CustomerTab, amount: i64) -> serde_json::Value {
    json!({ "payments": [{ "method": "tab", "amount_xaf": amount, "customer_tab_id": tab.id }] })
}

#[laravel::test]
async fn a_manager_opens_a_tab_and_field_staff_cannot(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = staff(&b.establishment, Role::Manager).await?;
    let url = format!("/establishments/{}/customer-tabs", b.establishment.id);
    let body = json!({ "customer_name": "Paul Mba", "phone": " 077 00 00 00 ", "credit_limit_xaf": 20_000 });

    app.post(&url)
        .acting_as(&b.cashier)
        .json(body.clone())
        .await
        .assert_forbidden();
    app.post(&url)
        .acting_as(&manager)
        .json(json!({ "customer_name": "", "credit_limit_xaf": -1 }))
        .await
        .assert_invalid(&["customer_name", "credit_limit_xaf"]);
    app.post(&url).acting_as(&manager).json(body).await.assert_redirect();

    let site = b.establishment.id;
    let tab = reload(async || {
        CustomerTab::query()
            .filter(CustomerTab::establishment_id.eq(site))
            .first_or_fail()
            .await
    })
    .await?;
    assert_eq!(tab.customer_name, "Paul Mba");
    assert_eq!(tab.phone.as_deref(), Some("077 00 00 00"));
    assert_eq!((tab.credit_limit_xaf, tab.current_balance_xaf), (20_000, 0));
    assert!(tab.is_active);
    assert_eq!(actions_of(site).await?, ["customer_tab.opened"]);

    // The till staff see the tabs of their site.
    app.get(&url).acting_as(&b.cashier).await.assert_ok();
    app.get(format!("/customer-tabs/{}", tab.id))
        .acting_as(&b.server)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn a_bill_goes_on_a_tab_within_its_limit(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let tab = open_tab(&b, "Paul Mba", 10_000).await?;
    let order = first_round(&app, &b).await?;

    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "tab", "amount_xaf": 5_000 }] }))
        .await
        .assert_invalid(&["payments"]);

    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(on_tab(&tab, 5_000))
        .await
        .assert_redirect_to("/pos");

    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 5_000);
    let lines = lines_of(&tab).await?;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].kind, TabTransactionType::Charge);
    assert_eq!(lines[0].order_id, Some(order.id));
    assert_eq!(lines[0].shift_id, Some(b.shift.id));
    assert_eq!(lines[0].amount_xaf, 5_000);
    let order_id = order.id;
    let paid = reload(async || Order::find_or_fail(order_id).await).await?;
    assert_eq!(paid.status, OrderStatus::Paid);
    let payments = reload(async || Payment::query().filter(Payment::order_id.eq(order_id)).get().await).await?;
    assert_eq!(payments.len(), 1);
    assert_eq!(payments[0].method, PaymentMethod::Tab);

    Ok(())
}

#[laravel::test]
async fn going_beyond_the_limit_needs_a_managers_pin(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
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
    let tab = open_tab(&b, "Paul Mba", 4_000).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/payments", order.id);

    // The till may say anything: the server reads the balance and the limit itself.
    app.post(&url)
        .acting_as(&b.cashier)
        .json(on_tab(&tab, 5_000))
        .await
        .assert_invalid(&["payments"]);
    let mut wrong = on_tab(&tab, 5_000);
    wrong["approver_id"] = json!(manager.id);
    wrong["pin"] = json!("0000");
    app.post(&url)
        .acting_as(&b.cashier)
        .json(wrong)
        .await
        .assert_invalid(&["pin"]);
    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 0);
    assert!(lines_of(&tab).await?.is_empty());

    let mut approved = on_tab(&tab, 5_000);
    approved["approver_id"] = json!(manager.id);
    approved["pin"] = json!(PIN);
    app.post(&url)
        .acting_as(&b.cashier)
        .json(approved)
        .await
        .assert_redirect_to("/pos");

    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 5_000);
    assert_eq!(
        actions_of(b.establishment.id).await?,
        ["pin.refused", "tab.limit_override"]
    );
    let site = b.establishment.id;
    let log = reload(async || {
        AuditLog::query()
            .filter(AuditLog::establishment_id.eq(site))
            .filter(AuditLog::action.eq("tab.limit_override"))
            .first_or_fail()
            .await
    })
    .await?;
    assert_eq!(log.user_id, b.cashier.id);
    assert_eq!(log.approved_by_user_id, Some(manager.id));
    assert_eq!(log.amount_xaf, Some(5_000));

    Ok(())
}

#[laravel::test]
async fn a_closed_tab_or_another_sites_tab_takes_no_bill(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let elsewhere = bar(establishment_of(&a.organization).await?).await?;
    let foreign = open_tab(&elsewhere, "Client d'ailleurs", 100_000).await?;
    let mut closed = open_tab(&b, "Ancien client", 100_000).await?;
    as_owner(async || update!(closed { is_active: false }).await).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/payments", order.id);

    app.post(&url)
        .acting_as(&b.cashier)
        .json(on_tab(&foreign, 5_000))
        .await
        .assert_invalid(&["payments"]);
    app.post(&url)
        .acting_as(&b.cashier)
        .json(on_tab(&closed, 5_000))
        .await
        .assert_invalid(&["payments"]);
    assert_eq!(tab_of(&foreign).await?.current_balance_xaf, 0);
    assert_eq!(tab_of(&closed).await?.current_balance_xaf, 0);

    // Nor does another site's staff see the tab.
    app.get(format!("/customer-tabs/{}", foreign.id))
        .acting_as(&b.cashier)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_repayment_goes_into_the_open_till_and_its_closing(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let tab = open_tab(&b, "Paul Mba", 10_000).await?;
    let order = first_round(&app, &b).await?;
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(on_tab(&tab, 5_000))
        .await
        .assert_redirect();
    let url = format!("/customer-tabs/{}/repayments", tab.id);

    app.post(&url)
        .acting_as(&b.server)
        .json(repayment("cash", 1_000))
        .await
        .assert_forbidden();
    app.post(&url)
        .acting_as(&b.cashier)
        .json(repayment("cash", 6_000))
        .await
        .assert_invalid(&["amount_xaf"]);
    app.post(&url)
        .acting_as(&b.cashier)
        .json(repayment("tab", 1_000))
        .await
        .assert_invalid(&["payment_method"]);
    app.post(&url)
        .acting_as(&b.cashier)
        .json(repayment("cash", 3_000))
        .await
        .assert_redirect_to(format!("/customer-tabs/{}", tab.id));
    app.post(&url)
        .acting_as(&b.cashier)
        .json(repayment("airtel_money", 2_000))
        .await
        .assert_redirect();

    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 0);
    let repayments: Vec<_> = lines_of(&tab)
        .await?
        .into_iter()
        .filter(|line| line.kind == TabTransactionType::Repayment)
        .map(|line| (line.payment_method, line.amount_xaf, line.shift_id))
        .collect();
    assert_eq!(
        repayments,
        [
            (Some(PaymentMethod::Cash), 3_000, Some(b.shift.id)),
            (Some(PaymentMethod::AirtelMoney), 2_000, Some(b.shift.id)),
        ]
    );

    // The bill on the tab is no money in the drawer; the repayments are.
    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 13_000, "declared_mobile_money_xaf": 2_000, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();
    let shift_id = b.shift.id;
    let shift = reload(async || Shift::find_or_fail(shift_id).await).await?;
    assert_eq!(shift.expected_cash_xaf, Some(13_000));
    assert_eq!(shift.expected_mobile_money_xaf, Some(2_000));
    assert_eq!(shift.discrepancy_xaf, Some(0));

    // With the till closed, no money can be paid back.
    let mut owing = tab_of(&tab).await?;
    as_owner(async || {
        update!(owing {
            current_balance_xaf: 1_000_i64
        })
        .await
    })
    .await?;
    app.post(&url)
        .acting_as(&b.cashier)
        .json(repayment("cash", 1_000))
        .await
        .assert_invalid(&["amount_xaf"]);

    Ok(())
}

#[laravel::test]
async fn a_repayment_sent_twice_is_recorded_once(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let tab = open_tab(&b, "Paul Mba", 10_000).await?;
    let order = first_round(&app, &b).await?;
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(on_tab(&tab, 5_000))
        .await
        .assert_redirect();
    let url = format!("/customer-tabs/{}/repayments", tab.id);
    let first = repayment("cash", 2_000);

    // A double click or a network retry sends the same key: one line, one balance change.
    for _ in 0..2 {
        app.post(&url)
            .acting_as(&b.cashier)
            .json(first.clone())
            .await
            .assert_redirect_to(format!("/customer-tabs/{}", tab.id));
    }
    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 3_000);

    // The same key with another amount or method is refused, never recorded.
    let mut other_amount = first.clone();
    other_amount["amount_xaf"] = json!(1_000);
    let mut other_method = first.clone();
    other_method["payment_method"] = json!("card");
    for body in [other_amount, other_method] {
        app.post(&url)
            .acting_as(&b.cashier)
            .json(body)
            .await
            .assert_invalid(&["idempotency_key"]);
    }
    let mut without_key = repayment("cash", 1_000);
    without_key.as_object_mut().unwrap().remove("idempotency_key");
    app.post(&url)
        .acting_as(&b.cashier)
        .json(without_key)
        .await
        .assert_invalid(&["idempotency_key"]);

    // A replay that arrives after the closing still finds its repayment.
    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({ "declared_cash_xaf": 12_000, "declared_mobile_money_xaf": 0, "declared_card_xaf": 0 }))
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&b.cashier)
        .json(first)
        .await
        .assert_redirect_to(format!("/customer-tabs/{}", tab.id));

    let repayments: Vec<_> = lines_of(&tab)
        .await?
        .into_iter()
        .filter(|line| line.kind == TabTransactionType::Repayment)
        .map(|line| (line.amount_xaf, line.idempotency_key.is_some()))
        .collect();
    assert_eq!(repayments, [(2_000, true)]);
    assert_eq!(tab_of(&tab).await?.current_balance_xaf, 3_000);

    Ok(())
}

#[laravel::test]
async fn a_manager_changes_the_limit_and_it_is_journaled(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = staff(&b.establishment, Role::Manager).await?;
    let tab = open_tab(&b, "Paul Mba", 10_000).await?;
    let url = format!("/customer-tabs/{}", tab.id);
    let body = json!({ "customer_name": "Paul Mba", "phone": "", "credit_limit_xaf": 25_000, "is_active": true });

    app.put(&url)
        .acting_as(&b.cashier)
        .json(body.clone())
        .await
        .assert_forbidden();
    app.put(&url)
        .acting_as(&manager)
        .json(body)
        .await
        .assert_redirect_to(&url);
    app.put(&url)
        .acting_as(&manager)
        .json(json!({ "customer_name": "Paul M.", "phone": null, "credit_limit_xaf": 25_000, "is_active": false }))
        .await
        .assert_redirect();

    let tab = tab_of(&tab).await?;
    assert_eq!(
        (tab.customer_name.as_str(), tab.credit_limit_xaf, tab.is_active),
        ("Paul M.", 25_000, false)
    );
    assert_eq!(actions_of(b.establishment.id).await?, ["customer_tab.limit_changed"]);

    Ok(())
}

#[laravel::test]
async fn tab_history_is_append_only_and_balances_never_go_negative(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let tab = open_tab(&b, "Paul Mba", 10_000).await?;
    let (tab_id, site, org, shift_id, user_id) =
        (tab.id, b.establishment.id, a.organization.id, b.shift.id, b.cashier.id);
    let key = str::uuid();

    as_owner(async || {
        create!(TabTransaction {
            organization_id: org,
            establishment_id: site,
            customer_tab_id: tab_id,
            order_id: None,
            shift_id: Some(shift_id),
            kind: TabTransactionType::Repayment,
            amount_xaf: 500_i64,
            payment_method: Some(PaymentMethod::Cash),
            recorded_by_user_id: user_id,
            idempotency_key: Some(key),
        })
        .await
    })
    .await?;

    assert!(refused(db::query!("UPDATE tab_transactions SET amount_xaf = 1")).await?);
    assert!(refused(db::query!("DELETE FROM tab_transactions")).await?);
    assert!(refused(db::query!("UPDATE customer_tabs SET current_balance_xaf = -1")).await?);
    // One key records one repayment, and a charge carries none.
    assert!(
        refused(db::query!(
            "INSERT INTO tab_transactions (organization_id, establishment_id, customer_tab_id, shift_id, type, amount_xaf, payment_method, recorded_by_user_id, idempotency_key)
             SELECT organization_id, establishment_id, id, {shift_id}, 'repayment', 100, 'cash', {user_id}, {key} FROM customer_tabs WHERE id = {tab_id}"
        ))
        .await?
    );
    assert!(
        refused(db::query!(
            "INSERT INTO tab_transactions (organization_id, establishment_id, customer_tab_id, shift_id, type, amount_xaf, recorded_by_user_id, idempotency_key)
             SELECT organization_id, establishment_id, id, {shift_id}, 'charge', 100, {user_id}, gen_random_uuid() FROM customer_tabs WHERE id = {tab_id}"
        ))
        .await?
    );
    // A repayment always names its method and its till.
    assert!(
        refused(db::query!(
            "INSERT INTO tab_transactions (organization_id, establishment_id, customer_tab_id, type, amount_xaf, recorded_by_user_id)
             SELECT organization_id, establishment_id, id, 'repayment', 100, {user_id} FROM customer_tabs WHERE id = {tab_id}"
        ))
        .await?
    );

    Ok(())
}
