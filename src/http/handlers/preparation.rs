use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::events::ServiceUpdated;
use crate::models::{
    Destination, Establishment, Order, OrderItem, OrderStatus, PrepStatus, Product, Table, User, stations_of,
};

/// Which screen a manager watches; the bar and the kitchen staff always get their own.
#[laravel::query]
pub struct StationChoice {
    pub station: Option<Destination>,
}

/// A bill as the bar or the kitchen sees it: what to prepare and since when, never its price.
#[derive(Serialize)]
struct PrepTicket {
    order_id: i64,
    order_number: String,
    table: Option<String>,
    /// The least advanced step of its lines: the one a tap moves forward.
    status: PrepStatus,
    /// When the lines at that step were sent, for the timer.
    since: Timestamp,
    lines: Vec<PrepLine>,
}

#[derive(Serialize)]
struct PrepLine {
    id: i64,
    name: String,
    quantity: i32,
    prep_status: PrepStatus,
}

const ON_SCREEN: [PrepStatus; 3] = [PrepStatus::Pending, PrepStatus::Preparing, PrepStatus::Ready];

/// The bar and kitchen screen: one card per bill, oldest first, refreshed live as rounds come in.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(choice): Query<StationChoice>,
) -> laravel::Result<Page> {
    let Some(establishment_id) = user.establishment_id else {
        laravel::abort!(
            403,
            "L'écran de préparation est réservé au bar, à la cuisine et au gérant."
        );
    };
    let stations = stations_of(&user, establishment_id);
    let Some(default) = stations.first().copied() else {
        laravel::abort!(
            403,
            "L'écran de préparation est réservé au bar, à la cuisine et au gérant."
        );
    };
    let station = choice
        .station
        .filter(|station| stations.contains(station))
        .unwrap_or(default);
    let establishment = Establishment::find_or_fail(establishment_id).await?;

    Ok(inertia::render(
        "Preparation/Show",
        props! {
            "establishment_id" => establishment.id,
            "establishment_name" => establishment.name,
            station,
            stations,
            "tickets" => inertia::lazy(async move || tickets_of(establishment_id, station).await)
                .live(inertia::on(&ServiceUpdated { establishment_id })?),
        },
    ))
}

async fn tickets_of(establishment_id: i64, station: Destination) -> laravel::Result<Vec<PrepTicket>> {
    let names: HashMap<i64, String> = Product::query()
        .filter(Product::establishment_id.eq(establishment_id))
        .filter(Product::destination.eq(station))
        .get()
        .await?
        .into_iter()
        .map(|product| (product.id, product.name))
        .collect();

    let items = OrderItem::query()
        .filter(OrderItem::establishment_id.eq(establishment_id))
        .filter(OrderItem::product_id.is_in(names.keys().copied().collect::<Vec<_>>()))
        .filter(OrderItem::prep_status.is_in(ON_SCREEN))
        .order_by(OrderItem::id.asc())
        .get()
        .await?;

    let order_ids: Vec<i64> = items.iter().map(|item| item.order_id).collect();
    let orders: HashMap<i64, Order> = Order::query()
        .filter(Order::id.is_in(order_ids))
        .filter(Order::status.ne(OrderStatus::Cancelled))
        .get()
        .await?
        .into_iter()
        .map(|order| (order.id, order))
        .collect();
    let table_ids: Vec<i64> = orders.values().filter_map(|order| order.table_id).collect();
    let tables: HashMap<i64, String> = Table::query()
        .filter(Table::id.is_in(table_ids))
        .get()
        .await?
        .into_iter()
        .map(|table| (table.id, table.name))
        .collect();

    let mut by_order: Vec<(i64, Vec<OrderItem>)> = Vec::new();
    for item in items.into_iter().filter(|item| orders.contains_key(&item.order_id)) {
        match by_order.iter_mut().find(|(order_id, _)| *order_id == item.order_id) {
            Some((_, lines)) => lines.push(item),
            None => by_order.push((item.order_id, vec![item])),
        }
    }

    let mut tickets: Vec<PrepTicket> = by_order
        .into_iter()
        .filter_map(|(order_id, lines)| {
            let order = orders.get(&order_id)?;
            let status = ON_SCREEN
                .into_iter()
                .find(|step| lines.iter().any(|line| line.prep_status == *step))?;
            let since = lines
                .iter()
                .filter(|line| line.prep_status == status)
                .map(|line| line.created_at)
                .min()?;

            Some(PrepTicket {
                order_id,
                order_number: order.order_number.clone(),
                table: order.table_id.and_then(|table_id| tables.get(&table_id).cloned()),
                status,
                since,
                lines: lines
                    .into_iter()
                    .map(|line| PrepLine {
                        name: names.get(&line.product_id).cloned().unwrap_or_default(),
                        id: line.id,
                        quantity: line.quantity,
                        prep_status: line.prep_status,
                    })
                    .collect(),
            })
        })
        .collect();
    tickets.sort_by_key(|ticket| ticket.since);

    Ok(tickets)
}
