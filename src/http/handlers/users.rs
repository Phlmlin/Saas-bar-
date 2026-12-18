use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Establishment, Role, User, UserPolicy};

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

pub async fn show(user: Authenticated<User>, member: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view, &member).await?;

    Ok(inertia::render("Users/Show", props! { "user" => member }))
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
