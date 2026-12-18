use laravel::hash::{self, Password, PasswordHash};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::users;
use crate::models::{User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage_pin, route("user")))]
pub struct UpdatePin {
    #[validate(
        required.message("Saisissez un code PIN."),
        regex(r"\A[0-9]{4,6}\z").message("Le code PIN compte 4 à 6 chiffres."),
        confirmed.message("Les deux codes PIN ne correspondent pas.")
    )]
    pub pin: Password,
}

pub async fn update(mut member: User, Valid(input): Valid<UpdatePin>) -> laravel::Result<Redirect> {
    let pin_hash = hash::make(&input.pin).await?;
    update!(member {
        pin_hash: Some(pin_hash)
    })
    .await?;

    Ok(redirect!(users::show, &member).with("status", "Code PIN enregistré."))
}

pub async fn destroy(user: Authenticated<User>, mut member: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::manage_pin, &member).await?;

    update!(member {
        pin_hash: None::<PasswordHash>
    })
    .await?;

    Ok(redirect!(users::show, &member).with("status", "Code PIN retiré."))
}
