use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions::corrections;
use crate::actions::pin::Approval;
use crate::http::handlers::pos;
use crate::models::{Order, OrderPolicy, User};

/// Deletes a whole running ticket, approved by a manager's PIN.
#[laravel::input]
#[validate(authorize(OrderPolicy::update, route("order")))]
pub struct StoreCancellation {
    #[validate(
        required.message("Indiquez le motif de la suppression."),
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

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<StoreCancellation>,
) -> laravel::Result<Redirect> {
    let approval = Approval {
        approver_id: input.approver_id,
        pin: input.pin,
    };
    corrections::cancel_order(&user, &mut order, &input.reason, &approval).await?;

    Ok(redirect!(pos::show).with("status", format!("Commande n° {} supprimée.", order.order_number)))
}
