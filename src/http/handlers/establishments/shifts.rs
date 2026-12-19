use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::shifts;
use crate::http::handlers::terrain;
use crate::models::{Establishment, Shift, ShiftPolicy, ShiftStatus, User};

const HISTORY_LENGTH: u64 = 60;

#[laravel::input]
#[validate(authorize(ShiftPolicy::open, route("establishment")))]
pub struct OpenShift {
    #[validate(
        required.message("Saisissez le fond de caisse."),
        min_value(0).message("Le fond de caisse ne peut pas être négatif."),
        max_value(100_000_000).message("Le fond de caisse est trop élevé."),
        invalid = "Le fond de caisse est un nombre entier de FCFA."
    )]
    pub opening_float_xaf: i64,
}

/// One closing as the owner and the manager review it.
#[derive(Serialize)]
struct Closing {
    id: i64,
    status: ShiftStatus,
    /// `None` when the cashier is out of the viewer's sight.
    opened_by: Option<String>,
    opening_float_xaf: i64,
    declared_total_xaf: Option<i64>,
    expected_total_xaf: Option<i64>,
    discrepancy_xaf: Option<i64>,
    opened_at: Timestamp,
    closed_at: Option<Timestamp>,
}

/// The site's till sessions, latest first, with the gap found at each closing.
pub async fn index(user: Authenticated<User>, establishment: Establishment) -> laravel::Result<Page> {
    user.authorize(ShiftPolicy::view_any, &establishment).await?;

    let shifts = Shift::query()
        .filter(Shift::establishment_id.eq(establishment.id))
        .order_by(Shift::opened_at.desc())
        .order_by(Shift::id.desc())
        .limit(HISTORY_LENGTH)
        .get()
        .await?;
    let names = names_of(shifts.iter().map(|shift| shift.user_id).collect()).await?;

    let closings: Vec<Closing> = shifts
        .into_iter()
        .map(|shift| Closing {
            id: shift.id,
            status: shift.status,
            opened_by: names.get(&shift.user_id).cloned(),
            opening_float_xaf: shift.opening_float_xaf,
            declared_total_xaf: sum([
                shift.declared_cash_xaf,
                shift.declared_mobile_money_xaf,
                shift.declared_card_xaf,
            ]),
            expected_total_xaf: sum([
                shift.expected_cash_xaf,
                shift.expected_mobile_money_xaf,
                shift.expected_card_xaf,
            ]),
            discrepancy_xaf: shift.discrepancy_xaf,
            opened_at: shift.opened_at,
            closed_at: shift.closed_at,
        })
        .collect();

    Ok(inertia::render("Shifts/Index", props! { establishment, closings }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    establishment: Establishment,
    Valid(input): Valid<OpenShift>,
) -> laravel::Result<Redirect> {
    shifts::open(&user, &establishment, input.opening_float_xaf).await?;

    Ok(redirect!(terrain::show).with("status", "Caisse ouverte."))
}

pub async fn names_of(user_ids: Vec<i64>) -> laravel::Result<HashMap<i64, String>> {
    Ok(User::query()
        .filter(User::id.is_in(user_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.name))
        .collect())
}

fn sum(amounts: [Option<i64>; 3]) -> Option<i64> {
    amounts.into_iter().sum()
}
