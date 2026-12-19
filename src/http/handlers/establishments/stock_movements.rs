use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Establishment, Product, StockMovement, StockMovementPolicy, StockMovementType, User};

const JOURNAL_LENGTH: u64 = 100;

/// One line of the journal, with the names the page shows.
#[derive(Serialize)]
struct JournalEntry {
    id: i64,
    #[serde(rename = "type")]
    kind: StockMovementType,
    product_name: String,
    stock_unit: String,
    quantity_delta: Decimal,
    reason: Option<String>,
    /// `None` when the author is out of the viewer's sight: a manager cannot read the owner's
    /// account.
    author: Option<String>,
    created_at: Timestamp,
}

/// Current stock of every product of the site, and the latest movements.
pub async fn index(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(StockMovementPolicy::manage, &establishment).await?;

    let products = Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .order_by(Product::name.asc())
        .order_by(Product::id.asc())
        .get()
        .await?;
    let movements = journal(&establishment).await?;

    Ok(inertia::render(
        "Stock/Index",
        props! { establishment, products, movements },
    ))
}

async fn journal(establishment: &Establishment) -> laravel::Result<Vec<JournalEntry>> {
    let movements = StockMovement::query()
        .filter(StockMovement::establishment_id.eq(establishment.id))
        .with(StockMovement::product)
        .order_by(StockMovement::created_at.desc())
        .order_by(StockMovement::id.desc())
        .limit(JOURNAL_LENGTH)
        .get()
        .await?;

    let author_ids: Vec<i64> = movements.iter().map(|movement| movement.user_id).collect();
    let authors: HashMap<i64, String> = User::query()
        .filter(User::id.is_in(author_ids))
        .get()
        .await?
        .into_iter()
        .map(|author| (author.id, author.name))
        .collect();

    Ok(movements
        .into_iter()
        .map(|movement| JournalEntry {
            id: movement.id,
            kind: movement.kind,
            product_name: movement.product.name.clone(),
            stock_unit: movement.product.stock_unit.clone(),
            quantity_delta: movement.quantity_delta,
            reason: movement.reason,
            author: authors.get(&movement.user_id).cloned(),
            created_at: movement.created_at,
        })
        .collect())
}

/// The purchase and loss forms list the site's products on sale, with their current stock.
pub async fn form(component: &str, establishment: Establishment) -> laravel::Result<Page> {
    let products = products_on_sale(&establishment).await?;

    Ok(inertia::render(component, props! { establishment, products }))
}

pub async fn products_on_sale(establishment: &Establishment) -> laravel::Result<Vec<Product>> {
    Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .filter(Product::is_active.eq(true))
        .order_by(Product::name.asc())
        .order_by(Product::id.asc())
        .get()
        .await
}
