use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::stock;
use crate::http::handlers::establishments::stock_movements;
use crate::models::{Category, Establishment, StockMovementPolicy, User};

#[laravel::input]
pub struct CountedProduct {
    #[validate(required)]
    pub product_id: i64,
    /// Blank when the product wasn't counted this time.
    #[validate(
        min_value(0).message("La quantité comptée ne peut pas être négative."),
        max_value(99_999_999).message("La quantité comptée est trop élevée."),
        decimal(0, 2).message("La quantité a au plus deux décimales.")
    )]
    pub counted_quantity: Option<Decimal>,
}

/// A physical count of some or all of the site's products.
#[laravel::input]
#[validate(authorize(StockMovementPolicy::manage, route("establishment")))]
pub struct StoreInventory {
    #[validate(
        required.message("Saisissez au moins une quantité comptée."),
        max_items(2_000)
    )]
    pub counts: Vec<CountedProduct>,
    #[validate(
        required.message("Indiquez le motif de l'inventaire."),
        max_length(255).message("Le motif ne peut pas dépasser 255 caractères.")
    )]
    pub reason: String,
}

/// A product to count, without its theoretical stock.
#[derive(Serialize)]
struct CountSheetLine {
    id: i64,
    category_id: i64,
    name: String,
    stock_unit: String,
    pack_size: i32,
}

/// The form never shows the theoretical stock, so the count isn't steered by it.
pub async fn create(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(StockMovementPolicy::manage, &establishment).await?;

    let products: Vec<CountSheetLine> = stock_movements::products_on_sale(&establishment)
        .await?
        .into_iter()
        .map(|product| CountSheetLine {
            id: product.id,
            category_id: product.category_id,
            name: product.name,
            stock_unit: product.stock_unit,
            pack_size: product.pack_size,
        })
        .collect();
    let categories = Category::query()
        .filter(Category::establishment_id.eq(establishment.id))
        .order_by(Category::sort_order.asc())
        .order_by(Category::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Stock/Inventory",
        props! { establishment, categories, products },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<StoreInventory>,
) -> laravel::Result<Redirect> {
    let counted: Vec<_> = input
        .counts
        .into_iter()
        .enumerate()
        .filter_map(|(index, count)| {
            count
                .counted_quantity
                .map(|quantity| (index, count.product_id, quantity))
        })
        .collect();
    if counted.is_empty() {
        invalid!(counts => "Saisissez au moins une quantité comptée.");
    }

    // A rejected line must not leave the lines before it recorded: the request transaction only
    // rolls back on server errors.
    let adjusted = db::transaction(async |_| {
        let mut adjusted = 0;
        for &(index, product_id, ref quantity) in &counted {
            let field = format!("counts.{index}.product_id");
            if stock::count(
                &user,
                &establishment,
                product_id,
                quantity.clone(),
                &input.reason,
                &field,
            )
            .await?
            .is_some()
            {
                adjusted += 1;
            }
        }
        Ok(adjusted)
    })
    .await?;

    let status = match adjusted {
        0 => "Inventaire enregistré : aucun écart.".to_owned(),
        1 => "Inventaire enregistré : 1 écart corrigé.".to_owned(),
        count => format!("Inventaire enregistré : {count} écarts corrigés."),
    };

    Ok(redirect!(stock_movements::index, &establishment).with("status", status))
}
