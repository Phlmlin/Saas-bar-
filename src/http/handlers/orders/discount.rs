use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions::corrections;
use crate::actions::pin::Approval;
use crate::http::handlers::pos;
use crate::models::{Order, OrderPolicy, User};

/// An exceptional discount on a running bill, approved by a manager's PIN.
#[laravel::input]
#[validate(authorize(OrderPolicy::update, route("order")))]
pub struct UpdateDiscount {
    #[validate(
        required.message("Saisissez le montant de la remise."),
        min_value(0).message("La remise ne peut pas être négative.")
    )]
    pub discount_xaf: i64,
    #[validate(
        required.message("Indiquez le motif de la remise."),
        max_length(500).message("Le motif ne peut pas dépasser 500 caractères.")
    )]
    pub reason: String,
    #[validate(required.message("Choisissez le gérant qui valide."))]
    pub approver_id: i64,
    #[validate(
        required.message("Saisissez le code PIN du gérant."),
        regex(r"\A[0-9]{4,6}\z").message("Le code PIN compte 4 à 6 chiffres.")
    )]
    pub pin: Password,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<UpdateDiscount>,
) -> laravel::Result<Redirect> {
    let approval = Approval {
        approver_id: input.approver_id,
        pin: input.pin,
    };
    corrections::discount(&user, &mut order, input.discount_xaf, &input.reason, &approval).await?;

    Ok(redirect!(pos::show, order = order.id).with("status", "Remise appliquée."))
}
