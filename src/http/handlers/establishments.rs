pub mod categories;
pub mod customer_tabs;
pub mod inventories;
pub mod losses;
pub mod orders;
pub mod products;
pub mod purchases;
pub mod shifts;
pub mod stock_movements;
pub mod tables;

use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::actions::establishments::{self, OpenEstablishment};
use crate::models::{Establishment, EstablishmentPolicy, Organization, User};

#[laravel::input(fills = Establishment)]
#[validate(authorize(EstablishmentPolicy::update, route))]
pub struct UpdateEstablishment {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub city: Option<String>,
    #[validate(max_length(255))]
    pub address: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(user.is_owner(), 403)?;

    let establishments = Establishment::query()
        .filter(Establishment::visible_to(&user))
        .order_by(Establishment::name.asc())
        .order_by(Establishment::id.asc())
        .get()
        .await?;

    let plan = match user.organization_id.filter(|_| user.is_owner()) {
        Some(organization_id) => {
            let organization = Organization::find_or_fail(organization_id).await?;
            json!({
                "used": establishments::count(organization_id).await?,
                "max": organization.max_establishments,
            })
        }
        None => serde_json::Value::Null,
    };

    Ok(inertia::render("Establishments/Index", props! { establishments, plan }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<OpenEstablishment>,
) -> laravel::Result<Redirect> {
    let Some(organization_id) = user.organization_id else {
        laravel::abort!(403);
    };
    let establishment = establishments::open(organization_id, input).await?;

    Ok(redirect!(show, &establishment))
}

pub async fn show(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(EstablishmentPolicy::view, &establishment).await?;

    Ok(inertia::render("Establishments/Show", props! { establishment }))
}

pub async fn update(
    mut establishment: Establishment,
    Valid(input): Valid<UpdateEstablishment>,
) -> laravel::Result<Redirect> {
    update!(establishment { ..input }).await?;

    Ok(redirect!(show, &establishment))
}
