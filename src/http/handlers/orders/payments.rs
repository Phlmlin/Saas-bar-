use laravel::prelude::*;

use crate::actions::orders::{self, Tender};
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
        })
        .collect();
    orders::settle(&user, &mut order, tenders).await?;

    Ok(redirect!(pos::show).with("status", format!("Commande n° {} encaissée.", order.order_number)))
}
