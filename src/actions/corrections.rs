//! What changes a bill after it was sent: a cancelled line, a discount, a deleted ticket. Each
//! one needs a reason and a manager's PIN, and leaves a line in the anti-theft journal. A paid
//! bill is never corrected.

use laravel::db;
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::alerts;
use crate::actions::audit::{self, Entry};
use crate::actions::orders::{announce, follow_preparation, locked_order, release_table};
use crate::actions::pin::{self, Approval};
use crate::actions::stock;
use crate::models::{Order, OrderItem, OrderStatus, PrepStatus, User};

/// Cancels one line, with a manager's PIN: every line is sent to the bar or the kitchen as soon
/// as it is ordered, and a line nobody marked on the preparation screen may well have been
/// served. A line still waiting goes back to the stock; a started one stays sold.
pub async fn cancel_item(
    user: &User,
    order: &mut Order,
    item_id: i64,
    reason: &str,
    approval: &Approval,
) -> laravel::Result<()> {
    let approved_by = pin::approve(user, order.establishment_id, approval, "order_item.cancelled").await?;

    db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        ensure_unpaid(order)?;
        let item = OrderItem::query()
            .filter(OrderItem::id.eq(item_id))
            .filter(OrderItem::order_id.eq(order.id))
            .lock_for_update()
            .first()
            .await?;
        let Some(mut item) = item else {
            invalid!(item => "Cet article n'est pas sur ce ticket.");
        };
        if item.prep_status == PrepStatus::Cancelled {
            invalid!(item => "Cet article est déjà annulé.");
        }
        let started = item.prep_status != PrepStatus::Pending;

        let before = json!({
            "prep_status": item.prep_status,
            "quantity": item.quantity,
            "total_xaf": item.total_xaf,
            "order_total_xaf": order.total_xaf,
        });
        update!(item {
            prep_status: PrepStatus::Cancelled,
            cancelled_by_user_id: Some(user.id),
            approved_by_manager_id: Some(approved_by),
            cancellation_reason: Some(reason.to_owned()),
        })
        .await?;
        if !started {
            stock::restock(
                user,
                item.product_id,
                Decimal::from(item.quantity),
                format!("Annulation commande n° {}", order.order_number),
            )
            .await?;
        }

        let subtotal_xaf = order.subtotal_xaf - item.total_xaf;
        let discount_xaf = order.discount_xaf.min(subtotal_xaf);
        update!(order {
            subtotal_xaf,
            discount_xaf,
            total_xaf: subtotal_xaf - discount_xaf,
        })
        .await?;
        let remaining = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .filter(OrderItem::prep_status.ne(PrepStatus::Cancelled))
            .exists()
            .await?;
        if remaining {
            follow_preparation(order).await?;
        } else {
            update!(order {
                status: OrderStatus::Cancelled
            })
            .await?;
            release_table(order).await?;
        }

        audit::record(
            user,
            Entry {
                organization_id: order.organization_id,
                establishment_id: Some(order.establishment_id),
                approved_by: Some(approved_by),
                action: "order_item.cancelled",
                entity_type: "order_item",
                entity_id: item.id,
                amount_xaf: Some(item.total_xaf),
                before: Some(before),
                after: Some(json!({ "prep_status": "cancelled", "order_total_xaf": order.total_xaf })),
                reason: Some(reason.to_owned()),
            },
        )
        .await?;

        Ok(())
    })
    .await?;

    alerts::watch_cancellations(user, order.organization_id, order.establishment_id).await?;
    announce(order).await
}

/// An exceptional discount on the whole bill, always approved by a manager. It replaces any
/// earlier one; zero removes it. Offering the whole bill is a cancelled ticket, not a discount.
pub async fn discount(
    user: &User,
    order: &mut Order,
    amount_xaf: i64,
    reason: &str,
    approval: &Approval,
) -> laravel::Result<()> {
    let approved_by = pin::approve(user, order.establishment_id, approval, "order.discounted").await?;

    db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        ensure_unpaid(order)?;
        if amount_xaf < 0 || amount_xaf >= order.subtotal_xaf {
            invalid!(discount_xaf => "La remise doit rester inférieure au montant de la commande.");
        }

        let before = json!({ "discount_xaf": order.discount_xaf, "total_xaf": order.total_xaf });
        update!(order {
            discount_xaf: amount_xaf,
            total_xaf: order.subtotal_xaf - amount_xaf,
        })
        .await?;

        audit::record(
            user,
            Entry {
                organization_id: order.organization_id,
                establishment_id: Some(order.establishment_id),
                approved_by: Some(approved_by),
                action: "order.discounted",
                entity_type: "order",
                entity_id: order.id,
                amount_xaf: Some(amount_xaf),
                before: Some(before),
                after: Some(json!({ "discount_xaf": order.discount_xaf, "total_xaf": order.total_xaf })),
                reason: Some(reason.to_owned()),
            },
        )
        .await?;

        Ok(())
    })
    .await?;

    announce(order).await
}

/// Deletes a whole ticket, always approved by a manager. The bill stays on record as cancelled;
/// what the bar and the kitchen had not started goes back to the stock.
pub async fn cancel_order(user: &User, order: &mut Order, reason: &str, approval: &Approval) -> laravel::Result<()> {
    let approved_by = pin::approve(user, order.establishment_id, approval, "order.cancelled").await?;

    db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        ensure_unpaid(order)?;

        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .filter(OrderItem::prep_status.ne(PrepStatus::Cancelled))
            .lock_for_update()
            .get()
            .await?;
        for mut item in items {
            let started = item.prep_status != PrepStatus::Pending;
            update!(item {
                prep_status: PrepStatus::Cancelled,
                cancelled_by_user_id: Some(user.id),
                approved_by_manager_id: Some(approved_by),
                cancellation_reason: Some(reason.to_owned()),
            })
            .await?;
            if !started {
                stock::restock(
                    user,
                    item.product_id,
                    Decimal::from(item.quantity),
                    format!("Annulation commande n° {}", order.order_number),
                )
                .await?;
            }
        }

        let before = json!({ "status": order.status, "total_xaf": order.total_xaf });
        update!(order {
            status: OrderStatus::Cancelled
        })
        .await?;
        release_table(order).await?;

        audit::record(
            user,
            Entry {
                organization_id: order.organization_id,
                establishment_id: Some(order.establishment_id),
                approved_by: Some(approved_by),
                action: "order.cancelled",
                entity_type: "order",
                entity_id: order.id,
                amount_xaf: Some(order.total_xaf),
                before: Some(before),
                after: Some(json!({ "status": "cancelled" })),
                reason: Some(reason.to_owned()),
            },
        )
        .await?;

        Ok(())
    })
    .await?;

    alerts::watch_cancellations(user, order.organization_id, order.establishment_id).await?;
    announce(order).await
}

fn ensure_unpaid(order: &Order) -> laravel::Result<()> {
    if !order.status.is_unpaid() {
        invalid!(order => "Cette commande est close : elle ne peut plus être corrigée.");
    }

    Ok(())
}
