//! Orders, their lines and their payments. Prices and totals are read from the catalog here, and
//! each sale leaves the stock through a `sale` movement. Every function runs in a savepoint, so a
//! refused line leaves nothing behind even though the request transaction is committed.

use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::pin::{self, Approval};
use crate::actions::{shifts, stock, tabs};
use crate::events::{ServiceUpdated, SupervisionUpdated};
use crate::models::{
    Destination, Establishment, Order, OrderItem, OrderStatus, Payment, PaymentMethod, PrepStatus, Product, Shift,
    Table, TableStatus, User,
};

pub const MAX_LINES: usize = 50;
pub const MAX_QUANTITY: i32 = 100;

/// A product and how many of it, as the till sends them.
pub struct Line {
    pub product_id: i64,
    pub quantity: i32,
}

/// One part of a payment: the whole bill, or one of the two halves of a split payment.
pub struct Tender {
    pub method: PaymentMethod,
    pub amount_xaf: i64,
    pub reference: Option<String>,
    /// The tab a part paid by « Ardoise » goes on.
    pub customer_tab_id: Option<i64>,
}

/// Opens a bill with its first round. Sending the same `offline_client_id` again returns the bill
/// already recorded, so a double tap or a resent request never sells twice.
pub async fn open(
    user: &User,
    establishment: &Establishment,
    offline_client_id: Uuid,
    table_id: Option<i64>,
    lines: Vec<Line>,
) -> laravel::Result<Order> {
    if let Some(order) = recorded(establishment, offline_client_id).await? {
        return Ok(order);
    }

    let opened = db::transaction(async |_| {
        let shift = locked_open_shift(establishment, "lines").await?;
        // The till lock serializes the site's sales, so a replay that raced the first request
        // finds its order here.
        if let Some(order) = recorded(establishment, offline_client_id).await? {
            return Ok(order);
        }

        let table = match table_id {
            Some(table_id) => Some(free_table(establishment, table_id).await?),
            None => None,
        };
        let number = Order::query().filter(Order::shift_id.eq(shift.id)).count().await? + 1;

        let mut order = create!(Order {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            shift_id: shift.id,
            table_id: table.as_ref().map(|table| table.id),
            server_id: user.id,
            order_number: format!("{number:03}"),
            status: OrderStatus::Sent,
            offline_client_id,
        })
        .await?;
        add_lines(user, &mut order, lines).await?;

        if let Some(mut table) = table {
            update!(table {
                status: TableStatus::Occupied
            })
            .await?;
        }

        Ok(order)
    })
    .await;

    let order = match opened {
        Err(error) if db::is_unique_violation(&error) => match recorded(establishment, offline_client_id).await? {
            Some(order) => order,
            None => return Err(error),
        },
        result => result?,
    };
    announce(&order).await?;

    Ok(order)
}

/// Adds a round to a bill still unpaid. `known_items` is the number of lines the till showed:
/// a second tap on « Envoyer », or another server's round in between, finds a different count and
/// is refused instead of selling the round twice.
pub async fn add_round(user: &User, order: &mut Order, known_items: u64, lines: Vec<Line>) -> laravel::Result<()> {
    db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        if !order.status.is_unpaid() {
            invalid!(lines => "Cette commande est close : ouvrez-en une nouvelle.");
        }
        let current = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .count()
            .await?;
        if current != known_items {
            invalid!(lines => "Le ticket a changé entre-temps : vérifiez-le avant de renvoyer la tournée.");
        }

        add_lines(user, order, lines).await?;
        update!(order {
            status: OrderStatus::Sent
        })
        .await
    })
    .await?;

    announce(order).await
}

/// Records how the bill was paid: one method, or two for a split payment. The parts must add up
/// to the total the server worked out; a bill already paid is refused. A part put on a customer's
/// tab may go beyond its limit only with `override_approval`, a manager's PIN.
pub async fn settle(
    user: &User,
    order: &mut Order,
    tenders: Vec<Tender>,
    override_approval: Option<&Approval>,
) -> laravel::Result<()> {
    if tenders.is_empty() || tenders.len() > 2 {
        invalid!(payments => "Choisissez un ou deux moyens de paiement.");
    }
    if tenders.len() == 2 && tenders[0].method == tenders[1].method {
        invalid!(payments => "Un paiement mixte répartit le total sur deux moyens différents.");
    }
    if tenders
        .iter()
        .any(|tender| tender.method == PaymentMethod::Tab && tender.customer_tab_id.is_none())
    {
        invalid!(payments => "Choisissez l'ardoise du client.");
    }
    if tenders.iter().any(|tender| tender.amount_xaf <= 0) {
        invalid!(payments => "Chaque montant encaissé doit être positif.");
    }
    let on_tab = tenders.iter().any(|tender| tender.method == PaymentMethod::Tab);
    // Checked before the savepoint, so a wrong PIN stays in the journal when the payment is refused.
    let approved_by = match override_approval {
        Some(approval) if on_tab => {
            Some(pin::approve(user, order.establishment_id, approval, "tab.limit_override").await?)
        }
        _ => None,
    };

    db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        if !order.status.is_unpaid() {
            invalid!(payments => "Cette commande est déjà encaissée.");
        }
        let establishment = Establishment::find_or_fail(order.establishment_id).await?;
        let shift = locked_open_shift(&establishment, "payments").await?;

        let paid: i64 = tenders.iter().map(|tender| tender.amount_xaf).sum();
        if paid != order.total_xaf {
            invalid!(payments => format!(
                "Les paiements ({paid} FCFA) doivent égaler le total de la commande ({} FCFA).",
                order.total_xaf
            ));
        }

        for tender in tenders {
            if let (PaymentMethod::Tab, Some(customer_tab_id)) = (tender.method, tender.customer_tab_id) {
                tabs::charge(user, order, &shift, customer_tab_id, tender.amount_xaf, approved_by).await?;
            }
            create!(Payment {
                organization_id: order.organization_id,
                establishment_id: order.establishment_id,
                order_id: order.id,
                shift_id: shift.id,
                recorded_by_user_id: user.id,
                method: tender.method,
                amount_xaf: tender.amount_xaf,
                reference: tender
                    .reference
                    .map(|reference| reference.trim().to_owned())
                    .filter(|r| !r.is_empty()),
            })
            .await?;
        }
        update!(order {
            status: OrderStatus::Paid
        })
        .await?;
        release_table(order).await
    })
    .await?;

    announce(order).await
}

/// The guests asked for the bill: the floor plan shows it in amber.
pub async fn request_bill(order: &Order) -> laravel::Result<()> {
    let Some(table_id) = order.table_id else {
        invalid!(order => "Une commande au comptoir n'a pas de table.");
    };
    if !order.status.is_unpaid() {
        invalid!(order => "Cette commande est déjà encaissée.");
    }

    let mut table = Table::find_or_fail(table_id).await?;
    update!(table {
        status: TableStatus::BillRequested
    })
    .await?;

    announce(order).await
}

/// The step after `from` on the bar and kitchen screens.
pub fn next_step(from: PrepStatus) -> Option<PrepStatus> {
    match from {
        PrepStatus::Pending => Some(PrepStatus::Preparing),
        PrepStatus::Preparing => Some(PrepStatus::Ready),
        PrepStatus::Ready => Some(PrepStatus::Served),
        PrepStatus::Served | PrepStatus::Cancelled => None,
    }
}

/// Moves the lines of `station` that are at `from` one step further. Naming the step the screen
/// showed makes a second tap, or a colleague's tap on the same card, change nothing instead of
/// skipping a step. Returns how many lines moved.
pub async fn advance(order: &mut Order, station: Destination, from: PrepStatus) -> laravel::Result<u64> {
    let Some(to) = next_step(from) else {
        invalid!(from => "Ces articles ne sont plus en préparation.");
    };
    if station == Destination::None {
        invalid!(station => "Choisissez le bar ou la cuisine.");
    }

    let moved = db::transaction(async |_| {
        *order = locked_order(order.id).await?;
        let prepared = prepared_products(order, station).await?;
        let moved = update!(OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .filter(OrderItem::prep_status.eq(from))
            .filter(OrderItem::product_id.is_in(prepared)) {
            prep_status: to,
        })
        .await?;
        if moved > 0 {
            follow_preparation(order).await?;
        }

        Ok(moved)
    })
    .await?;

    if moved > 0 {
        ServiceUpdated {
            establishment_id: order.establishment_id,
        }
        .dispatch()
        .await?;
    }

    Ok(moved)
}

/// Keeps a running bill in step with its lines: ready once the bar and the kitchen have
/// everything ready, served once all of it left the pass. A paid bill stays paid.
pub(crate) async fn follow_preparation(order: &mut Order) -> laravel::Result<()> {
    if !matches!(
        order.status,
        OrderStatus::Sent | OrderStatus::Ready | OrderStatus::Served
    ) {
        return Ok(());
    }

    let items = OrderItem::query()
        .filter(OrderItem::order_id.eq(order.id))
        .filter(OrderItem::prep_status.ne(PrepStatus::Cancelled))
        .get()
        .await?;
    let product_ids: Vec<i64> = items.iter().map(|item| item.product_id).collect();
    let prepared: HashSet<i64> = Product::query()
        .filter(Product::id.is_in(product_ids))
        .filter(Product::destination.ne(Destination::None))
        .get()
        .await?
        .into_iter()
        .map(|product| product.id)
        .collect();
    let steps: Vec<PrepStatus> = items
        .iter()
        .filter(|item| prepared.contains(&item.product_id))
        .map(|item| item.prep_status)
        .collect();
    if steps.is_empty() {
        return Ok(());
    }

    let status = if steps.iter().all(|step| *step == PrepStatus::Served) {
        OrderStatus::Served
    } else if steps
        .iter()
        .all(|step| matches!(step, PrepStatus::Ready | PrepStatus::Served))
    {
        OrderStatus::Ready
    } else {
        OrderStatus::Sent
    };
    if status != order.status {
        update!(order { status }).await?;
    }

    Ok(())
}

async fn prepared_products(order: &Order, station: Destination) -> laravel::Result<Vec<i64>> {
    Ok(Product::query()
        .filter(Product::establishment_id.eq(order.establishment_id))
        .filter(Product::destination.eq(station))
        .get()
        .await?
        .into_iter()
        .map(|product| product.id)
        .collect())
}

/// Tells the site's screens and the owner's dashboard to refresh. Sent after the request commits.
pub(crate) async fn announce(order: &Order) -> laravel::Result<()> {
    ServiceUpdated {
        establishment_id: order.establishment_id,
    }
    .dispatch()
    .await?;
    SupervisionUpdated {
        organization_id: order.organization_id,
    }
    .dispatch()
    .await
}

async fn add_lines(user: &User, order: &mut Order, lines: Vec<Line>) -> laravel::Result<()> {
    if lines.is_empty() {
        invalid!(lines => "Ajoutez au moins un article.");
    }
    if lines.len() > MAX_LINES {
        invalid!(lines => "Une tournée compte au plus 50 lignes.");
    }

    let mut added = 0_i64;
    for line in lines {
        if !(1..=MAX_QUANTITY).contains(&line.quantity) {
            invalid!(lines => "Chaque quantité est comprise entre 1 et 100.");
        }
        let product = Product::query()
            .filter(Product::id.eq(line.product_id))
            .filter(Product::establishment_id.eq(order.establishment_id))
            .filter(Product::is_active.eq(true))
            .first()
            .await?;
        let Some(product) = product else {
            invalid!(lines => "Un article n'est plus proposé à la carte : retirez-le du ticket.");
        };

        let total_xaf = product.sale_price_xaf * i64::from(line.quantity);
        create!(OrderItem {
            organization_id: order.organization_id,
            establishment_id: order.establishment_id,
            order_id: order.id,
            product_id: product.id,
            quantity: line.quantity,
            unit_price_xaf: product.sale_price_xaf,
            total_xaf,
            prep_status: PrepStatus::Pending,
        })
        .await?;
        stock::sell(
            user,
            product.id,
            Decimal::from(line.quantity),
            format!("Commande n° {}", order.order_number),
        )
        .await?;
        added += total_xaf;
    }

    update!(order {
        subtotal_xaf += added,
        total_xaf += added,
    })
    .await
}

async fn recorded(establishment: &Establishment, offline_client_id: Uuid) -> laravel::Result<Option<Order>> {
    Order::query()
        .filter(Order::establishment_id.eq(establishment.id))
        .filter(Order::offline_client_id.eq(offline_client_id))
        .first()
        .await
}

pub(crate) async fn locked_order(order_id: i64) -> laravel::Result<Order> {
    Order::query()
        .filter(Order::id.eq(order_id))
        .lock_for_update()
        .first_or_fail()
        .await
}

async fn locked_open_shift(establishment: &Establishment, field: &str) -> laravel::Result<Shift> {
    match shifts::locked_open_shift_of(establishment.id).await? {
        Some(shift) => Ok(shift),
        None => {
            invalid!(field.to_owned() => "La caisse est fermée : ouvrez-la avant d'encaisser ou de prendre une commande.")
        }
    }
}

async fn free_table(establishment: &Establishment, table_id: i64) -> laravel::Result<Table> {
    let table = Table::query()
        .filter(Table::id.eq(table_id))
        .filter(Table::establishment_id.eq(establishment.id))
        .lock_for_update()
        .first()
        .await?;
    let Some(table) = table else {
        invalid!(table_id => "Choisissez une table de cet établissement.");
    };

    let unpaid = Order::query()
        .filter(Order::table_id.eq(table.id))
        .filter(Order::status.is_in([
            OrderStatus::Open,
            OrderStatus::Sent,
            OrderStatus::Ready,
            OrderStatus::Served,
        ]))
        .exists()
        .await?;
    if unpaid {
        invalid!(table_id => "Cette table a déjà une commande en cours : ajoutez-y la tournée.");
    }

    Ok(table)
}

pub(crate) async fn release_table(order: &Order) -> laravel::Result<()> {
    if let Some(table_id) = order.table_id {
        let mut table = Table::find_or_fail(table_id).await?;
        update!(table {
            status: TableStatus::Free
        })
        .await?;
    }

    Ok(())
}
