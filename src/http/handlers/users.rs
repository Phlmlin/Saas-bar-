pub mod pin;

use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Establishment, Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
pub struct StoreUser {
    #[validate(
        required.message("Saisissez le nom de l'employé."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Saisissez l'adresse e-mail de connexion."),
        email.message("Saisissez une adresse e-mail valide."),
        max_length(255).message("L'adresse e-mail ne peut pas dépasser 255 caractères.")
    )]
    pub email: String,
    #[validate(max_length(50).message("Le téléphone ne peut pas dépasser 50 caractères."))]
    pub phone: Option<String>,
    #[validate(
        required.message("Saisissez un mot de passe."),
        min_length(8).message("Le mot de passe compte au moins 8 caractères.")
    )]
    pub password: Password,
    #[validate(one_of([Role::Manager, Role::Cashier, Role::Server, Role::Bar, Role::Kitchen])
        .message("Choisissez un rôle d'établissement."))]
    pub role: Role,
    #[validate(required.message("Choisissez un établissement."))]
    pub establishment_id: i64,
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::update, route))]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(one_of([Role::Manager, Role::Cashier, Role::Server, Role::Bar, Role::Kitchen]))]
    pub role: Role,
    pub establishment_id: i64,
    pub is_active: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .filter(User::visible_to(&user))
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::create, ()).await?;

    let establishments = Establishment::query()
        .filter(Establishment::visible_to(&user))
        .order_by(Establishment::name.asc())
        .get()
        .await?;
    let roles: &[Role] = if user.is_owner() { &Role::LOCAL } else { &Role::FIELD };

    Ok(inertia::render("Users/Create", props! { establishments, roles }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    // A manager staffs only their own establishment, and never with another manager.
    if !user.is_owner() {
        laravel::abort_unless(
            input.role.is_field() && user.establishment_id == Some(input.establishment_id),
            403,
        )?;
    }

    let establishment = Establishment::find(input.establishment_id)
        .await?
        .filter(|establishment| establishment.is_visible_to(&user));
    let Some(establishment) = establishment else {
        laravel::abort!(404);
    };

    // Emails are unique across every tenant, and row level security hides the other tenants'
    // accounts from a lookup, so the unique index decides. The savepoint keeps the request's
    // transaction usable after a conflict.
    let created = db::transaction(async |_| {
        create!(User {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            name: &input.name,
            email: &input.email,
            phone: input.phone.as_deref(),
            password_hash: &input.password,
            role: input.role,
        })
        .await
    })
    .await;

    match created {
        Ok(member) => Ok(redirect!(show, &member)),
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(email => "Cette adresse e-mail est déjà utilisée par un autre compte.")
        }
        Err(error) => Err(error),
    }
}

pub async fn show(user: Authenticated<User>, member: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view, &member).await?;

    let has_pin = member.pin_hash.is_some();
    let can_manage_pin = user.authorize(UserPolicy::manage_pin, &member).await.is_ok();

    Ok(inertia::render(
        "Users/Show",
        props! { "user" => member, has_pin, can_manage_pin },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut member: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let moves_or_promotes = input.role == Role::Manager || member.establishment_id != Some(input.establishment_id);
    laravel::abort_if(moves_or_promotes && !user.is_owner(), 403)?;

    let establishment = Establishment::find(input.establishment_id).await?;
    laravel::abort_unless(
        establishment.is_some_and(|establishment| establishment.is_visible_to(&user)),
        404,
    )?;

    update!(member { ..input }).await?;

    Ok(redirect!(show, &member))
}
