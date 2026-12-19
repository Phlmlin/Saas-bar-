use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{
    Category, CategoryPolicy, Destination, Establishment, Product, ProductPolicy, STOCK_UNITS, User, normalize_sku,
};

#[laravel::input(fills = Product)]
#[validate(authorize(CategoryPolicy::create, route("establishment")))]
pub struct StoreProduct {
    #[validate(required.message("Choisissez une catégorie."))]
    pub category_id: i64,
    #[validate(
        required.message("Saisissez le nom du produit."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[validate(max_length(64).message("Le code article ne peut pas dépasser 64 caractères."))]
    pub sku: Option<String>,
    #[validate(
        required.message("Saisissez le prix de vente."),
        min_value(0).message("Le prix de vente ne peut pas être négatif.")
    )]
    pub sale_price_xaf: i64,
    #[validate(min_value(0).message("Le coût d'achat ne peut pas être négatif."))]
    pub cost_price_xaf: i64,
    #[validate(required.message("Choisissez une destination."))]
    pub destination: Destination,
    #[validate(
        required.message("Choisissez une unité de stock."),
        one_of(["bouteille", "verre", "plat"]).message("Choisissez une unité de stock proposée.")
    )]
    pub stock_unit: String,
    #[validate(
        required.message("Saisissez le conditionnement."),
        min_value(1).message("Le conditionnement compte au moins une unité.")
    )]
    pub pack_size: i32,
    #[validate(
        required.message("Indiquez le nombre de verres par bouteille."),
        min_value(1).message("Une bouteille sert au moins un verre."),
        max_value(1000).message("Le nombre de verres par bouteille est trop élevé.")
    )]
    pub doses_per_unit: i32,
    #[validate(
        min_value(0).message("Le seuil d'alerte ne peut pas être négatif."),
        max_value(99_999_999).message("Le seuil d'alerte est trop élevé.")
    )]
    pub alert_threshold: Decimal,
}

#[laravel::input(fills = Product)]
#[validate(authorize(ProductPolicy::update, route))]
pub struct UpdateProduct {
    #[validate(required.message("Choisissez une catégorie."))]
    pub category_id: i64,
    #[validate(
        required.message("Saisissez le nom du produit."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[validate(max_length(64).message("Le code article ne peut pas dépasser 64 caractères."))]
    pub sku: Option<String>,
    #[validate(
        required.message("Saisissez le prix de vente."),
        min_value(0).message("Le prix de vente ne peut pas être négatif.")
    )]
    pub sale_price_xaf: i64,
    #[validate(min_value(0).message("Le coût d'achat ne peut pas être négatif."))]
    pub cost_price_xaf: i64,
    #[validate(required.message("Choisissez une destination."))]
    pub destination: Destination,
    #[validate(
        required.message("Choisissez une unité de stock."),
        one_of(["bouteille", "verre", "plat"]).message("Choisissez une unité de stock proposée.")
    )]
    pub stock_unit: String,
    #[validate(
        required.message("Saisissez le conditionnement."),
        min_value(1).message("Le conditionnement compte au moins une unité.")
    )]
    pub pack_size: i32,
    #[validate(
        required.message("Indiquez le nombre de verres par bouteille."),
        min_value(1).message("Une bouteille sert au moins un verre."),
        max_value(1000).message("Le nombre de verres par bouteille est trop élevé.")
    )]
    pub doses_per_unit: i32,
    #[validate(
        min_value(0).message("Le seuil d'alerte ne peut pas être négatif."),
        max_value(99_999_999).message("Le seuil d'alerte est trop élevé.")
    )]
    pub alert_threshold: Decimal,
    pub is_active: bool,
}

pub async fn index(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::create, &establishment).await?;

    let categories = categories_of(&establishment).await?;
    let products = Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .order_by(Product::name.asc())
        .order_by(Product::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Catalog/Index",
        props! { establishment, categories, products },
    ))
}

pub async fn create(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(CategoryPolicy::create, &establishment).await?;

    form("Catalog/Products/Create", &establishment, None).await
}

pub async fn store(establishment: Establishment, Valid(input): Valid<StoreProduct>) -> laravel::Result<Redirect> {
    let sku = checked_sku(&establishment, input.sku.as_deref(), None).await?;
    ensure_category_belongs(&establishment, input.category_id).await?;

    create!(Product {
        organization_id: establishment.organization_id,
        establishment_id: establishment.id,
        sku,
        ..input
    })
    .await?;

    Ok(redirect!(index, &establishment))
}

pub async fn edit(user: Authenticated<User>, product: Product) -> laravel::Result<Page> {
    user.authorize(ProductPolicy::update, &product).await?;
    let establishment = Establishment::find_or_fail(product.establishment_id).await?;

    form("Catalog/Products/Edit", &establishment, Some(product)).await
}

pub async fn update(mut product: Product, Valid(input): Valid<UpdateProduct>) -> laravel::Result<Redirect> {
    let establishment = Establishment::find_or_fail(product.establishment_id).await?;
    let sku = checked_sku(&establishment, input.sku.as_deref(), Some(product.id)).await?;
    ensure_category_belongs(&establishment, input.category_id).await?;

    update!(product { sku, ..input }).await?;

    Ok(redirect!(index, &establishment))
}

async fn form(component: &str, establishment: &Establishment, product: Option<Product>) -> laravel::Result<Page> {
    let categories = categories_of(establishment).await?;

    Ok(inertia::render(
        component,
        props! {
            establishment,
            categories,
            product,
            "stock_units" => STOCK_UNITS,
        },
    ))
}

async fn categories_of(establishment: &Establishment) -> laravel::Result<Vec<Category>> {
    Category::query()
        .filter(Category::establishment_id.eq(establishment.id))
        .order_by(Category::sort_order.asc())
        .order_by(Category::name.asc())
        .get()
        .await
}

/// A product only ever joins a category of its own site; the foreign key enforces it too.
async fn ensure_category_belongs(establishment: &Establishment, category_id: i64) -> laravel::Result<()> {
    let belongs = Category::query()
        .filter(Category::id.eq(category_id))
        .filter(Category::establishment_id.eq(establishment.id))
        .exists()
        .await?;
    if !belongs {
        invalid!(category_id => "Choisissez une catégorie de cet établissement.");
    }

    Ok(())
}

async fn checked_sku(
    establishment: &Establishment,
    sku: Option<&str>,
    except: Option<i64>,
) -> laravel::Result<Option<String>> {
    let Some(sku) = normalize_sku(sku) else {
        return Ok(None);
    };

    let mut taken = Product::query()
        .filter(Product::establishment_id.eq(establishment.id))
        .filter(Product::sku.eq(&sku));
    if let Some(id) = except {
        taken = taken.filter(Product::id.ne(id));
    }
    if taken.exists().await? {
        invalid!(sku => "Un autre produit de cet établissement utilise déjà ce code article.");
    }

    Ok(Some(sku))
}
