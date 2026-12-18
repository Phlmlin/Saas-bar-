use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Establishment, EstablishmentPolicy, User};

#[laravel::input(fills = Establishment)]
#[validate(authorize(EstablishmentPolicy::create))]
pub struct StoreEstablishment {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub city: Option<String>,
    #[validate(max_length(255))]
    pub address: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
}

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
    let establishments = Establishment::query()
        .filter(Establishment::visible_to(&user))
        .order_by(Establishment::name.asc())
        .order_by(Establishment::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Establishments/Index", props! { establishments }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreEstablishment>,
) -> laravel::Result<Redirect> {
    let Some(organization_id) = user.organization_id else {
        laravel::abort!(403);
    };
    let establishment = create!(Establishment {
        organization_id,
        ..input
    })
    .await?;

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
