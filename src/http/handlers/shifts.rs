pub mod closure;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::current_establishment;
use crate::http::handlers::establishments::shifts;
use crate::models::{Role, Shift, ShiftPolicy, User};

/// A closed till as its recap shows it, once the blind count is recorded.
#[derive(Serialize)]
struct Recap {
    id: i64,
    opened_by: Option<String>,
    opening_float_xaf: i64,
    declared_cash_xaf: Option<i64>,
    declared_mobile_money_xaf: Option<i64>,
    declared_card_xaf: Option<i64>,
    expected_cash_xaf: Option<i64>,
    expected_mobile_money_xaf: Option<i64>,
    expected_card_xaf: Option<i64>,
    discrepancy_xaf: Option<i64>,
    closing_note: Option<String>,
    opened_at: Timestamp,
    closed_at: Option<Timestamp>,
}

/// The closings of the site the user is working on. An owner looking at all of their sites is
/// asked to pick one first.
pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Response> {
    laravel::abort_unless(user.is_owner() || user.role == Role::Manager, 403)?;

    Ok(match current_establishment::selected(&user, &session).await? {
        Some(establishment) => redirect!(shifts::index, &establishment).into_response(),
        None => inertia::render("Shifts/SelectEstablishment", props! {}).into_response(),
    })
}

/// The recap of a closed till. An open one has nothing to show yet but its closing form.
pub async fn show(user: Authenticated<User>, shift: Shift) -> laravel::Result<Response> {
    user.authorize(ShiftPolicy::view, &shift).await?;

    if shift.is_open() {
        return Ok(redirect!(closure::create, &shift).into_response());
    }

    let opened_by = shifts::names_of(vec![shift.user_id]).await?.remove(&shift.user_id);
    let recap = Recap {
        id: shift.id,
        opened_by,
        opening_float_xaf: shift.opening_float_xaf,
        declared_cash_xaf: shift.declared_cash_xaf,
        declared_mobile_money_xaf: shift.declared_mobile_money_xaf,
        declared_card_xaf: shift.declared_card_xaf,
        expected_cash_xaf: shift.expected_cash_xaf,
        expected_mobile_money_xaf: shift.expected_mobile_money_xaf,
        expected_card_xaf: shift.expected_card_xaf,
        discrepancy_xaf: shift.discrepancy_xaf,
        closing_note: shift.closing_note,
        opened_at: shift.opened_at,
        closed_at: shift.closed_at,
    };
    let reviews = user.is_owner() || user.manages(shift.establishment_id);

    Ok(inertia::render(
        "Shifts/Show",
        props! { "shift" => recap, "establishment_id" => shift.establishment_id, reviews },
    )
    .into_response())
}
