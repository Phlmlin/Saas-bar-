//! Orders, their lines and their payments. Prices and totals are read from the catalog here, and
//! each sale leaves the stock through a `sale` movement. Every function runs in a savepoint, so a
//! refused line leaves nothing behind even though the request transaction is committed.

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::actions::{shifts, stock};
use crate::models::{
    Establishment, Order, OrderItem, OrderStatus, Payment, PaymentMethod, PrepStatus, Product, Shift, Table,
    TableStatus, User,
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

    match opened {
        Err(error) if db::is_unique_violation(&error) => match recorded(establishment, offline_client_id).await? {
            Some(order) => Ok(order),
            None => Err(error),
        },
        result => result,
    }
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
    .await
}

/// Records how the bill was paid: one method, or two for a split payment. The parts must add up
/// to the total the server worked out; a bill already paid is refused.
pub async fn settle(user: &User, order: &mut Order, tenders: Vec<Tender>) -> laravel::Result<()> {
    if tenders.is_empty() || tenders.len() > 2 {
        invalid!(payments => "Choisissez un ou deux moyens de paiement.");
    }
    if tenders.len() == 2 && tenders[0].method == tenders[1].method {
        invalid!(payments => "Un paiement mixte répartit le total sur deux moyens différents.");
    }
    if tenders.iter().any(|tender| tender.method == PaymentMethod::Tab) {
        invalid!(payments => "L'ardoise n'est pas encore disponible à la caisse.");
    }
    if tenders.iter().any(|tender| tender.amount_xaf <= 0) {
        invalid!(payments => "Chaque montant encaissé doit être positif.");
    }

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
    .await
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

async fn locked_order(order_id: i64) -> laravel::Result<Order> {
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

async fn release_table(order: &Order) -> laravel::Result<()> {
    if let Some(table_id) = order.table_id {
        let mut table = Table::find_or_fail(table_id).await?;
        update!(table {
            status: TableStatus::Free
        })
        .await?;
    }

    Ok(())
}
