use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::{pin, shifts};
use crate::events::ServiceUpdated;
use crate::models::{
    Category, CustomerTab, Establishment, Order, OrderItem, OrderStatus, PrepStatus, Product, Table, User,
    serves_guests,
};

/// Which bill the till opens on: an order already running, or a table to start one on.
#[laravel::query]
pub struct PosSelection {
    pub order: Option<i64>,
    pub table: Option<i64>,
}

/// A product as the till shows it: no cost price, no theoretical stock, only whether it runs low.
#[derive(Serialize)]
struct MenuItem {
    id: i64,
    category_id: i64,
    name: String,
    sale_price_xaf: i64,
    stock_unit: String,
    low_stock: bool,
}

#[derive(Serialize)]
struct RunningOrder {
    id: i64,
    order_number: String,
    table_id: Option<i64>,
    status: OrderStatus,
    total_xaf: i64,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct TicketLine {
    id: i64,
    product_id: i64,
    name: String,
    quantity: i32,
    unit_price_xaf: i64,
    total_xaf: i64,
    prep_status: PrepStatus,
}

#[derive(Serialize)]
struct Ticket {
    id: i64,
    order_number: String,
    table_id: Option<i64>,
    status: OrderStatus,
    subtotal_xaf: i64,
    discount_xaf: i64,
    total_xaf: i64,
    lines: Vec<TicketLine>,
}

/// The fast till: the menu on the left, the bill on the right. It lives on the staff member's own
/// site, and the floor plan picks the table.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(selection): Query<PosSelection>,
) -> laravel::Result<Page> {
    let Some(establishment_id) = user.establishment_id.filter(|site| serves_guests(&user, *site)) else {
        laravel::abort!(
            403,
            "La caisse est réservée au personnel de salle, à la caisse et au gérant."
        );
    };
    let establishment = Establishment::find_or_fail(establishment_id).await?;

    let categories = Category::query()
        .filter(Category::establishment_id.eq(establishment.id))
        .order_by(Category::sort_order.asc())
        .order_by(Category::name.asc())
        .get()
        .await?;
    let menu: Vec<MenuItem> = Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .filter(Product::is_active.eq(true))
        .order_by(Product::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|product| MenuItem {
            low_stock: product.alert_threshold > laravel::numeric::Decimal::from(0)
                && product.stock_quantity <= product.alert_threshold,
            id: product.id,
            category_id: product.category_id,
            name: product.name,
            sale_price_xaf: product.sale_price_xaf,
            stock_unit: product.stock_unit,
        })
        .collect();

    let id = establishment.id;
    let service = inertia::on(&ServiceUpdated { establishment_id: id })?;
    let (table, order) = (selection.table, selection.order);

    Ok(inertia::render(
        "Pos/Show",
        props! {
            "establishment" => establishment.clone(),
            categories,
            "products" => menu,
            "tables" => inertia::lazy(async move || tables_of(id).await).live(service.clone()),
            "orders" => inertia::lazy(async move || running_of(id).await).live(service.clone()),
            "ticket" => inertia::lazy(async move || {
                // A table with a running bill opens that bill.
                let order_id = match (order, table) {
                    (Some(order), _) => Some(order),
                    (None, Some(table)) => running_of(id)
                        .await?
                        .into_iter()
                        .find(|order| order.table_id == Some(table))
                        .map(|order| order.id),
                    (None, None) => None,
                };
                match order_id {
                    Some(order_id) => ticket_of(id, order_id).await,
                    None => Ok(None),
                }
            })
            .live(service.clone()),
            "selected_table_id" => selection.table,
            "till_open" => inertia::lazy(async move || till_open(id).await)
                .live(service),
            "new_order_key" => laravel::str::uuid(),
            "approvers" => inertia::lazy(async || pin::approvers().await),
            "customer_tabs" => inertia::lazy(async move || open_tabs_of(id).await),
        },
    ))
}

/// The tabs a bill can go on, with what they owe: the till warns before the limit, the server
/// enforces it.
async fn open_tabs_of(establishment_id: i64) -> laravel::Result<Vec<CustomerTab>> {
    CustomerTab::query()
        .filter(CustomerTab::establishment_id.eq(establishment_id))
        .filter(CustomerTab::is_active.eq(true))
        .order_by(CustomerTab::customer_name.asc())
        .get()
        .await
}

async fn till_open(establishment_id: i64) -> laravel::Result<bool> {
    Ok(shifts::open_shift_of(establishment_id).await?.is_some())
}

async fn tables_of(establishment_id: i64) -> laravel::Result<Vec<Table>> {
    Table::query()
        .filter(Table::establishment_id.eq(establishment_id))
        .order_by(Table::zone.asc())
        .order_by(Table::name.asc())
        .get()
        .await
}

async fn running_of(establishment_id: i64) -> laravel::Result<Vec<RunningOrder>> {
    Ok(Order::query()
        .filter(Order::establishment_id.eq(establishment_id))
        .filter(Order::status.is_in([
            OrderStatus::Open,
            OrderStatus::Sent,
            OrderStatus::Ready,
            OrderStatus::Served,
        ]))
        .order_by(Order::created_at.asc())
        .get()
        .await?
        .into_iter()
        .map(|order| RunningOrder {
            id: order.id,
            order_number: order.order_number,
            table_id: order.table_id,
            status: order.status,
            total_xaf: order.total_xaf,
            created_at: order.created_at,
        })
        .collect())
}

async fn ticket_of(establishment_id: i64, order_id: i64) -> laravel::Result<Option<Ticket>> {
    let Some(order) = Order::query()
        .filter(Order::id.eq(order_id))
        .filter(Order::establishment_id.eq(establishment_id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .order_by(OrderItem::id.asc())
        .get()
        .await?;
    let product_ids: Vec<i64> = items.iter().map(|item| item.product_id).collect();
    let names: HashMap<i64, String> = Product::query()
        .filter(Product::id.is_in(product_ids))
        .get()
        .await?
        .into_iter()
        .map(|product| (product.id, product.name))
        .collect();

    Ok(Some(Ticket {
        id: order.id,
        order_number: order.order_number,
        table_id: order.table_id,
        status: order.status,
        subtotal_xaf: order.subtotal_xaf,
        discount_xaf: order.discount_xaf,
        total_xaf: order.total_xaf,
        lines: items
            .into_iter()
            .map(|item| TicketLine {
                name: names.get(&item.product_id).cloned().unwrap_or_default(),
                id: item.id,
                product_id: item.product_id,
                quantity: item.quantity,
                unit_price_xaf: item.unit_price_xaf,
                total_xaf: item.total_xaf,
                prep_status: item.prep_status,
            })
            .collect(),
    }))
}
