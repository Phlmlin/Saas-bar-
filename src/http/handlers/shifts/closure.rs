use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::shifts::{self as till, Count};
use crate::http::handlers::establishments::shifts;
use crate::http::handlers::shifts::show;
use crate::http::handlers::terrain;
use crate::models::{Shift, ShiftPolicy, User};

#[laravel::input]
#[validate(authorize(ShiftPolicy::close, route("shift")))]
pub struct CloseShift {
    #[validate(
        required.message("Saisissez les espèces comptées."),
        min_value(0).message("Le montant ne peut pas être négatif."),
        max_value(1_000_000_000).message("Le montant est trop élevé."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub declared_cash_xaf: i64,
    #[validate(
        required.message("Saisissez le total Airtel Money et Moov Money."),
        min_value(0).message("Le montant ne peut pas être négatif."),
        max_value(1_000_000_000).message("Le montant est trop élevé."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub declared_mobile_money_xaf: i64,
    #[validate(
        required.message("Saisissez le total carte bancaire."),
        min_value(0).message("Le montant ne peut pas être négatif."),
        max_value(1_000_000_000).message("Le montant est trop élevé."),
        invalid = "Le montant est un nombre entier de FCFA."
    )]
    pub declared_card_xaf: i64,
    #[validate(max_length(1000).message("Le commentaire ne peut pas dépasser 1 000 caractères."))]
    pub closing_note: Option<String>,
}

/// Only what the cashier needs to count: no expected amount, no sale total, not even the float.
#[derive(Serialize)]
struct OpenTill {
    id: i64,
    opened_by: Option<String>,
    opened_at: Timestamp,
}

pub async fn create(user: Authenticated<User>, shift: Shift) -> laravel::Result<Response> {
    user.authorize(ShiftPolicy::close, &shift).await?;

    if !shift.is_open() {
        return Ok(redirect!(show, &shift).into_response());
    }

    let opened_by = shifts::names_of(vec![shift.user_id]).await?.remove(&shift.user_id);
    let till = OpenTill {
        id: shift.id,
        opened_by,
        opened_at: shift.opened_at,
    };

    Ok(inertia::render("Shifts/Close", props! { "shift" => till }).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    mut shift: Shift,
    Valid(input): Valid<CloseShift>,
) -> laravel::Result<Redirect> {
    till::close(
        &user,
        &mut shift,
        Count {
            cash_xaf: input.declared_cash_xaf,
            mobile_money_xaf: input.declared_mobile_money_xaf,
            card_xaf: input.declared_card_xaf,
            note: input.closing_note,
        },
    )
    .await?;

    // A cashier who closed a colleague's till doesn't get to see its recap.
    if user.authorize(ShiftPolicy::view, &shift).await.is_err() {
        return Ok(redirect!(terrain::show).with("status", "Caisse clôturée."));
    }

    Ok(redirect!(show, &shift).with("status", "Caisse clôturée."))
}
