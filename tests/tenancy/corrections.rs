use app::models::{
    AuditLog, Order, OrderStatus, PrepStatus, Product, Role, StockMovement, StockMovementType, Table, TableStatus, User,
};
use app::testing::as_owner;
use laravel::db;
use laravel::hash;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant};
use crate::pos::{Bar, bar, first_round, items_of, orders_of, reload};

const PIN: &str = "4826";

async fn with_pin(member: User, pin: &str) -> laravel::Result<User> {
    let pin_hash = hash::make(pin).await?;
    let mut member = member;
    as_owner(async || {
        update!(member {
            pin_hash: Some(pin_hash)
        })
        .await
    })
    .await?;

    Ok(member)
}

async fn journal(establishment_id: i64) -> laravel::Result<Vec<AuditLog>> {
    as_owner(async || {
        AuditLog::query()
            .filter(AuditLog::establishment_id.eq(establishment_id))
            .order_by(AuditLog::id.asc())
            .get()
            .await
    })
    .await
}

async fn restocks_of(product: &Product) -> laravel::Result<Vec<StockMovement>> {
    let id = product.id;
    as_owner(async || {
        StockMovement::query()
            .filter(StockMovement::product_id.eq(id))
            .filter(StockMovement::kind.eq(StockMovementType::CancellationRestock))
            .get()
            .await
    })
    .await
}

async fn reloaded(order: &Order) -> laravel::Result<Order> {
    let id = order.id;
    reload(async || Order::find_or_fail(id).await).await
}

/// The kitchen starts on the brochette, so cancelling it needs a manager.
async fn start_kitchen(app: &Application, b: &Bar, order: &Order) -> laravel::Result<()> {
    let cook = staff(&b.establishment, Role::Kitchen).await?;
    app.post(format!("/orders/{}/preparation", order.id))
        .acting_as(&cook)
        .json(json!({ "station": "kitchen", "from": "pending" }))
        .await
        .assert_redirect();

    Ok(())
}

async fn refused(query: db::Query<'_>) -> bool {
    db::transaction(async |_| query.statement().await.map(|_| ()))
        .await
        .is_err()
}

#[laravel::test]
async fn a_line_still_waiting_is_cancelled_with_a_pin_and_goes_back_to_stock(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = with_pin(staff(&b.establishment, Role::Manager).await?, PIN).await?;
    let order = first_round(&app, &b).await?;
    let regab = items_of(&order).await?.remove(0);
    let url = format!("/orders/{}/item-cancellations", order.id);

    // Nothing marked it on the bar screen, yet it may have been served: the PIN is still needed.
    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "item_id": regab.id, "reason": "" }))
        .await
        .assert_invalid(&["reason", "approver_id", "pin"]);
    assert_eq!(items_of(&order).await?[0].prep_status, PrepStatus::Pending);

    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "item_id": regab.id, "reason": "Erreur de saisie", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_redirect_to(format!("/pos?order={}", order.id));

    let item = items_of(&order).await?.remove(0);
    assert_eq!(item.prep_status, PrepStatus::Cancelled);
    assert_eq!(item.cancelled_by_user_id, Some(b.server.id));
    assert_eq!(item.approved_by_manager_id, Some(manager.id));
    assert_eq!(item.cancellation_reason.as_deref(), Some("Erreur de saisie"));
    let order = reloaded(&order).await?;
    assert_eq!((order.subtotal_xaf, order.total_xaf), (2_000, 2_000));
    assert_eq!(order.status, OrderStatus::Sent);
    let restocks = restocks_of(&b.regab).await?;
    assert_eq!(restocks.len(), 1);
    assert_eq!(restocks[0].quantity_delta, Decimal::from(2));

    let log = journal(b.establishment.id).await?.remove(0);
    assert_eq!(log.action, "order_item.cancelled");
    assert_eq!(log.user_id, b.server.id);
    assert_eq!(log.approved_by_user_id, Some(manager.id));
    assert_eq!(log.amount_xaf, Some(3_000));
    assert_eq!(log.reason.as_deref(), Some("Erreur de saisie"));

    // Cancelling it twice changes nothing.
    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "item_id": regab.id, "reason": "Encore", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_invalid(&["item"]);
    assert_eq!(restocks_of(&b.regab).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_started_line_needs_a_managers_pin(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = with_pin(staff(&b.establishment, Role::Manager).await?, PIN).await?;
    let order = first_round(&app, &b).await?;
    start_kitchen(&app, &b, &order).await?;
    let brochette = items_of(&order).await?.remove(1);
    let url = format!("/orders/{}/item-cancellations", order.id);

    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "item_id": brochette.id, "reason": "Client parti", "approver_id": manager.id, "pin": "1111" }))
        .await
        .assert_invalid_messages(&[("pin", "Code PIN incorrect.")]);
    assert_eq!(items_of(&order).await?[1].prep_status, PrepStatus::Preparing);
    let refusal = journal(b.establishment.id).await?.remove(0);
    assert_eq!(refusal.action, "pin.refused");
    assert_eq!(refusal.entity_id, manager.id);

    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "item_id": brochette.id, "reason": "Client parti", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_redirect();

    let item = items_of(&order).await?.remove(1);
    assert_eq!(item.prep_status, PrepStatus::Cancelled);
    assert_eq!(item.approved_by_manager_id, Some(manager.id));
    // The kitchen already used it: nothing goes back to the stock.
    assert!(restocks_of(&b.brochette).await?.is_empty());
    let log = journal(b.establishment.id).await?.remove(1);
    assert_eq!(log.action, "order_item.cancelled");
    assert_eq!(log.approved_by_user_id, Some(manager.id));
    assert_eq!(reloaded(&order).await?.total_xaf, 3_000);

    Ok(())
}

#[laravel::test]
async fn only_a_manager_of_the_site_or_an_owner_approves(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let order = first_round(&app, &b).await?;
    let colleague = with_pin(staff(&b.establishment, Role::Cashier).await?, PIN).await?;
    let stranger = with_pin(staff(&other.establishment, Role::Manager).await?, PIN).await?;
    let owner = with_pin(a.owner.clone(), PIN).await?;
    let url = format!("/orders/{}/cancellation", order.id);

    for approver in [&colleague, &stranger] {
        app.post(&url)
            .acting_as(&b.server)
            .json(json!({ "reason": "Test", "approver_id": approver.id, "pin": PIN }))
            .await
            .assert_invalid(&["pin"]);
    }
    assert_eq!(reloaded(&order).await?.status, OrderStatus::Sent);

    app.get("/pos")
        .acting_as(&b.server)
        .await
        .assert_inertia()
        .has_count("approvers", 1)
        .equals("approvers.0.id", owner.id)
        .missing("approvers.0.pin_hash");

    app.post(&url)
        .acting_as(&b.server)
        .json(json!({ "reason": "Ticket en double", "approver_id": owner.id, "pin": PIN }))
        .await
        .assert_redirect_to("/pos");
    assert_eq!(reloaded(&order).await?.status, OrderStatus::Cancelled);

    Ok(())
}

#[laravel::test]
async fn a_deleted_ticket_frees_the_table_and_restocks_what_was_not_started(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = with_pin(staff(&b.establishment, Role::Manager).await?, PIN).await?;
    let order = first_round(&app, &b).await?;
    start_kitchen(&app, &b, &order).await?;

    app.post(format!("/orders/{}/cancellation", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "reason": "Clients partis sans commander", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_redirect();

    let order = reloaded(&order).await?;
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert!(
        items_of(&order)
            .await?
            .iter()
            .all(|item| item.prep_status == PrepStatus::Cancelled)
    );
    assert_eq!(restocks_of(&b.regab).await?.len(), 1);
    assert!(restocks_of(&b.brochette).await?.is_empty());
    let table_id = b.table.id;
    let table = reload(async || Table::find_or_fail(table_id).await).await?;
    assert_eq!(table.status, TableStatus::Free);
    let log = journal(b.establishment.id).await?.pop().expect("journal entry");
    assert_eq!(
        (log.action.as_str(), log.amount_xaf, log.approved_by_user_id),
        ("order.cancelled", Some(5_000), Some(manager.id))
    );

    // The table takes a new bill right away.
    first_round(&app, &b).await?;
    assert_eq!(orders_of(&b.establishment).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_discount_is_approved_and_the_bill_is_paid_at_its_new_total(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = with_pin(staff(&b.establishment, Role::Manager).await?, PIN).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/discount", order.id);

    app.put(&url)
        .acting_as(&b.cashier)
        .json(json!({ "discount_xaf": 500, "reason": "Fidélité" }))
        .await
        .assert_invalid(&["approver_id", "pin"]);
    app.put(&url)
        .acting_as(&b.cashier)
        .json(json!({ "discount_xaf": 5_000, "reason": "Offert", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_invalid(&["discount_xaf"]);

    app.put(&url)
        .acting_as(&b.cashier)
        .json(json!({ "discount_xaf": 500, "reason": "Fidélité", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_redirect();
    let order = reloaded(&order).await?;
    assert_eq!(
        (order.subtotal_xaf, order.discount_xaf, order.total_xaf),
        (5_000, 500, 4_500)
    );

    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 5_000 }] }))
        .await
        .assert_invalid(&["payments"]);
    app.post(format!("/orders/{}/payments", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "payments": [{ "method": "cash", "amount_xaf": 4_500 }] }))
        .await
        .assert_redirect();

    // A paid bill is never corrected afterwards.
    app.post(format!("/orders/{}/item-cancellations", order.id))
        .acting_as(&b.cashier)
        .json(json!({ "item_id": items_of(&order).await?[0].id, "reason": "Après coup", "approver_id": manager.id, "pin": PIN }))
        .await
        .assert_invalid(&["order"]);

    let log = journal(b.establishment.id).await?.pop().expect("journal entry");
    assert_eq!((log.action.as_str(), log.amount_xaf), ("order.discounted", Some(500)));

    Ok(())
}

#[laravel::test]
async fn repeated_wrong_pins_lock_the_approver(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = with_pin(staff(&b.establishment, Role::Manager).await?, PIN).await?;
    let order = first_round(&app, &b).await?;
    let url = format!("/orders/{}/cancellation", order.id);

    for _ in 0..10 {
        app.post(&url)
            .acting_as(&b.server)
            .json(json!({ "reason": "Essai", "approver_id": manager.id, "pin": "0000" }))
            .await
            .assert_invalid(&["pin"]);
    }
    // Even the right PIN waits now.
    let response = app
        .post(&url)
        .acting_as(&b.server)
        .json(json!({ "reason": "Essai", "approver_id": manager.id, "pin": PIN }))
        .await;
    response.assert_invalid(&["pin"]);
    assert_eq!(reloaded(&order).await?.status, OrderStatus::Sent);
    assert_eq!(journal(b.establishment.id).await?.len(), 10);

    Ok(())
}

#[laravel::test]
async fn a_till_gap_is_journaled_and_the_journal_is_append_only(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = bar(a.establishment.clone()).await?;
    let manager = staff(&b.establishment, Role::Manager).await?;

    // Float 10 000, nothing sold: 9 000 counted is a 1 000 FCFA gap.
    app.post(format!("/shifts/{}/closure", b.shift.id))
        .acting_as(&b.cashier)
        .json(json!({
            "declared_cash_xaf": 9_000,
            "declared_mobile_money_xaf": 0,
            "declared_card_xaf": 0,
            "closing_note": "Billet manquant",
        }))
        .await
        .assert_redirect();
    let log = journal(b.establishment.id).await?.remove(0);
    assert_eq!(
        (log.action.as_str(), log.amount_xaf, log.user_id),
        ("shift.discrepancy", Some(-1_000), b.cashier.id)
    );

    assert!(refused(db::query!("UPDATE audit_logs SET reason = 'effacé'")).await);
    assert!(refused(db::query!("DELETE FROM audit_logs")).await);

    app.get("/audit-logs")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("AuditLogs/Index")
        .has_count("entries", 1)
        .equals("entries.0.action", "shift.discrepancy")
        .equals("entries.0.user", b.cashier.name.clone());
    app.get("/audit-logs")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("selected_establishment_id", b.establishment.id)
        .has_count("entries", 1);
    for member in [b.cashier.clone(), b.server.clone()] {
        app.get("/audit-logs").acting_as(&member).await.assert_forbidden();
    }

    let other = tenant().await?;
    app.get("/audit-logs")
        .acting_as(&other.owner)
        .await
        .assert_inertia()
        .has_count("entries", 0);

    Ok(())
}
