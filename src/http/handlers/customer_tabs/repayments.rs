use laravel::prelude::*;

use crate::actions::tabs;
use crate::http::handlers::establishments::customer_tabs;
use crate::models::{CustomerTab, CustomerTabPolicy, PaymentMethod, User};

/// Money a customer pays back on their tab, at the till.
#[laravel::input]
#[validate(authorize(CustomerTabPolicy::repay, route("customer_tab")))]
pub struct StoreRepayment {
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
    tabs::repay(&user, &mut tab, input.payment_method, input.amount_xaf).await?;

    Ok(redirect!(customer_tabs::show, &tab).with("status", "Remboursement enregistré."))
}
