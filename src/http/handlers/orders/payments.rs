use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions::orders::{self, Tender};
use crate::actions::pin::Approval;
use crate::http::handlers::pos;
use crate::models::{Order, OrderPolicy, PaymentMethod, User};

#[laravel::input]
pub struct PaymentPart {
    #[validate(
        required.message("Choisissez le moyen de paiement."),
        invalid = "Choisissez un moyen de paiement proposé."
    )]
    pub method: PaymentMethod,
    #[validate(
        required.message("Saisissez le montant encaissé."),
        min_value(1).message("Le montant encaissé doit être positif."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub amount_xaf: i64,
    #[validate(max_length(255).message("La référence ne peut pas dépasser 255 caractères."))]
    pub reference: Option<String>,
    /// The customer's tab, for the part paid by « Ardoise ».
    pub customer_tab_id: Option<i64>,
}

/// How the guests paid, on the spot: one method, or two for a split payment.
#[laravel::input]
#[validate(authorize(OrderPolicy::update, route("order")))]
pub struct StorePayment {
    #[validate(
        required.message("Choisissez un moyen de paiement."),
        max_items(2).message("Un paiement mixte se répartit sur deux moyens au plus.")
    )]
    pub payments: Vec<PaymentPart>,
    /// A manager's approval, only to put a bill on a tab beyond its limit.
    pub approver_id: Option<i64>,
    #[validate(regex(r"\A[0-9]{4,6}\z").message("Le code PIN compte 4 à 6 chiffres."))]
    pub pin: Option<Password>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut order: Order,
    Valid(input): Valid<StorePayment>,
) -> laravel::Result<Redirect> {
    let tenders = input
        .payments
        .into_iter()
        .map(|part| Tender {
            method: part.method,
            amount_xaf: part.amount_xaf,
            reference: part.reference,
            customer_tab_id: part.customer_tab_id,
        })
        .collect();
    let approval = match (input.approver_id, input.pin) {
        (Some(approver_id), Some(pin)) => Some(Approval { approver_id, pin }),
        _ => None,
    };
    orders::settle(&user, &mut order, tenders, approval.as_ref()).await?;

    Ok(redirect!(pos::show).with("status", format!("Commande n° {} encaissée.", order.order_number)))
}
