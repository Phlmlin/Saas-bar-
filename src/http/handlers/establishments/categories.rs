use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::establishments::products;
use crate::models::{Category, CategoryPolicy, Establishment, Product, User};

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::create, route("establishment")))]
pub struct StoreCategory {
    #[validate(
        required.message("Saisissez le nom de la catégorie."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[validate(min_value(0).message("L'ordre d'affichage doit être positif."))]
    #[serde(default)]
    pub sort_order: i32,
}

#[laravel::input(fills = Category)]
#[validate(authorize(CategoryPolicy::update, route))]
pub struct UpdateCategory {
    #[validate(
        required.message("Saisissez le nom de la catégorie."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[validate(min_value(0).message("L'ordre d'affichage doit être positif."))]
    pub sort_order: i32,
}

pub async fn store(establishment: Establishment, Valid(input): Valid<StoreCategory>) -> laravel::Result<Redirect> {
    ensure_name_is_free(establishment.id, &input.name, None).await?;

    create!(Category {
        organization_id: establishment.organization_id,
        establishment_id: establishment.id,
        ..input
    })
    .await?;

    Ok(redirect!(products::index, &establishment))
}

pub async fn update(mut category: Category, Valid(input): Valid<UpdateCategory>) -> laravel::Result<Redirect> {
    ensure_name_is_free(category.establishment_id, &input.name, Some(category.id)).await?;

    update!(category { ..input }).await?;

    Ok(redirect!(products::index, category.establishment_id))
}

pub async fn destroy(user: Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::delete, &category).await?;

    let has_products = Product::query()
        .filter(Product::category_id.eq(category.id))
        .exists()
        .await?;
    if has_products {
        invalid!(category => "Déplacez ou désactivez d'abord les produits de cette catégorie.");
    }

    let establishment_id = category.establishment_id;
    category.delete().await?;

    Ok(redirect!(products::index, establishment_id))
}

async fn ensure_name_is_free(establishment_id: i64, name: &str, except: Option<i64>) -> laravel::Result<()> {
    let mut query = Category::query()
        .filter(Category::establishment_id.eq(establishment_id))
        .filter(Category::name.eq(name));
    if let Some(id) = except {
        query = query.filter(Category::id.ne(id));
    }

    if query.exists().await? {
        invalid!(name => "Une catégorie porte déjà ce nom dans cet établissement.");
    }

    Ok(())
}
