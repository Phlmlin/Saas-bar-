use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Establishment, SUGGESTED_ZONES, Table, TablePolicy, TableStatus, User};

#[laravel::input(fills = Table)]
#[validate(authorize(TablePolicy::create, route("establishment")))]
pub struct StoreTable {
    #[validate(
        required.message("Saisissez le nom de la table."),
        max_length(50).message("Le nom ne peut pas dépasser 50 caractères.")
    )]
    pub name: String,
    #[validate(
        required.message("Indiquez la zone de la table."),
        max_length(50).message("La zone ne peut pas dépasser 50 caractères.")
    )]
    pub zone: String,
    #[validate(
        min_value(1).message("Une table compte au moins une place."),
        max_value(500).message("Le nombre de places est trop élevé.")
    )]
    pub capacity: Option<i32>,
}

#[laravel::input(fills = Table)]
#[validate(authorize(TablePolicy::update, route))]
pub struct UpdateTable {
    #[validate(
        required.message("Saisissez le nom de la table."),
        max_length(50).message("Le nom ne peut pas dépasser 50 caractères.")
    )]
    pub name: String,
    #[validate(
        required.message("Indiquez la zone de la table."),
        max_length(50).message("La zone ne peut pas dépasser 50 caractères.")
    )]
    pub zone: String,
    #[validate(
        min_value(1).message("Une table compte au moins une place."),
        max_value(500).message("Le nombre de places est trop élevé.")
    )]
    pub capacity: Option<i32>,
}

pub async fn index(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(TablePolicy::create, &establishment).await?;

    let tables = tables_of(&establishment).await?;

    Ok(inertia::render(
        "Tables/Index",
        props! {
            establishment,
            tables,
            "suggested_zones" => SUGGESTED_ZONES,
        },
    ))
}

pub async fn store(establishment: Establishment, Valid(input): Valid<StoreTable>) -> laravel::Result<Redirect> {
    ensure_name_is_free(establishment.id, &input.name, None).await?;

    create!(Table {
        organization_id: establishment.organization_id,
        establishment_id: establishment.id,
        ..input
    })
    .await?;

    Ok(redirect!(index, &establishment))
}

pub async fn update(mut table: Table, Valid(input): Valid<UpdateTable>) -> laravel::Result<Redirect> {
    ensure_name_is_free(table.establishment_id, &input.name, Some(table.id)).await?;

    update!(table { ..input }).await?;

    Ok(redirect!(index, table.establishment_id))
}

/// Only a free table goes: one with guests seated or a bill pending is still in use.
pub async fn destroy(user: Authenticated<User>, table: Table) -> laravel::Result<Redirect> {
    user.authorize(TablePolicy::delete, &table).await?;

    if table.status != TableStatus::Free {
        invalid!(table => "Cette table est en cours d'utilisation : attendez qu'elle soit libérée.");
    }

    let establishment_id = table.establishment_id;
    table.delete().await?;

    Ok(redirect!(index, establishment_id))
}

/// Every table of the site, by zone then name. The pages sort names naturally (Table 2 before
/// Table 10).
pub async fn tables_of(establishment: &Establishment) -> laravel::Result<Vec<Table>> {
    Table::query()
        .filter(Table::establishment_id.eq(establishment.id))
        .order_by(Table::zone.asc())
        .order_by(Table::name.asc())
        .get()
        .await
}

/// Names compare without regard to case, like the unique index on `lower(name)`.
async fn ensure_name_is_free(establishment_id: i64, name: &str, except: Option<i64>) -> laravel::Result<()> {
    // `like` is `ilike` on PostgreSQL; escaping the wildcards leaves a plain comparison.
    let exact = name.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
    let mut query = Table::query()
        .filter(Table::establishment_id.eq(establishment_id))
        .filter(Table::name.like(exact));
    if let Some(id) = except {
        query = query.filter(Table::id.ne(id));
    }

    if query.exists().await? {
        invalid!(name => "Une table porte déjà ce nom dans cet établissement.");
    }

    Ok(())
}
