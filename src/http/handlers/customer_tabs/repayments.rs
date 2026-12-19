use laravel::prelude::*;
use laravel::str::Uuid;

use crate::actions::tabs::{self, Repayment};
use crate::http::handlers::establishments::customer_tabs;
use crate::models::{CustomerTab, CustomerTabPolicy, PaymentMethod, User};

/// Money a customer pays back on their tab, at the till.
#[laravel::input]
#[validate(authorize(CustomerTabPolicy::repay, route("customer_tab")))]
pub struct StoreRepayment {
    /// Generated once per repayment by the till, and sent again unchanged on any retry.
    #[validate(
        required.message("La clé de remboursement manque : rechargez la page."),
        invalid = "La clé de remboursement est invalide : rechargez la page."
    )]
    pub idempotency_key: Uuid,
    #[validate(
        required.message("Choisissez le moyen de paiement."),
        invalid = "Choisissez un moyen de paiement proposé."
    )]
    pub payment_method: PaymentMethod,
    #[validate(
        required.message("Saisissez le montant remboursé."),
        min_value(1).message("Le montant remboursé doit être positif."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub amount_xaf: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut tab: CustomerTab,
    Valid(input): Valid<StoreRepayment>,
) -> laravel::Result<Redirect> {
    let repayment = Repayment {
        idempotency_key: input.idempotency_key,
        payment_method: input.payment_method,
        amount_xaf: input.amount_xaf,
    };
    tabs::repay(&user, &mut tab, &repayment).await?;

    Ok(redirect!(customer_tabs::show, &tab).with("status", "Remboursement enregistré."))
}
