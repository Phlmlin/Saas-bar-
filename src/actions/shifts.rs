//! Till sessions and their blind closing. The expected amounts are worked out here, at closing
//! time, and never leave the server before the count is recorded.

use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit::Entry;
use crate::actions::{alerts, tabs};
use crate::events::SupervisionUpdated;

use crate::models::{Establishment, Payment, PaymentMethod, Shift, ShiftStatus, User};

/// What the cashier counted, by payment family, before seeing any expected amount.
pub struct Count {
    pub cash_xaf: i64,
    pub mobile_money_xaf: i64,
    pub card_xaf: i64,
    pub note: Option<String>,
}

/// The shift open on a site, if any.
pub async fn open_shift_of(establishment_id: i64) -> laravel::Result<Option<Shift>> {
    Shift::query()
        .filter(Shift::establishment_id.eq(establishment_id))
        .filter(Shift::status.eq(ShiftStatus::Open))
        .first()
        .await
}

/// The shift open on a site, locked until the end of the transaction so the site's sales and
/// its closing never interleave.
pub async fn locked_open_shift_of(establishment_id: i64) -> laravel::Result<Option<Shift>> {
    Shift::query()
        .filter(Shift::establishment_id.eq(establishment_id))
        .filter(Shift::status.eq(ShiftStatus::Open))
        .lock_for_update()
        .first()
        .await
}

/// Opens the site's till with the float the cashier puts in the drawer.
pub async fn open(user: &User, establishment: &Establishment, opening_float_xaf: i64) -> laravel::Result<Shift> {
    // Serializes openings on one site: a concurrent request waits here, then sees the shift the
    // first one opened.
    Establishment::query()
        .filter(Establishment::id.eq(establishment.id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if open_shift_of(establishment.id).await?.is_some() {
        invalid!(opening_float_xaf => "Une caisse est déjà ouverte sur cet établissement.");
    }

    create!(Shift {
        organization_id: establishment.organization_id,
        establishment_id: establishment.id,
        user_id: user.id,
        opening_float_xaf,
    })
    .await
}

/// Records the blind count, then the expected amounts and the gap between them.
/// Records the count and the gap with what the till expected. A gap goes to the anti-theft
/// journal, where the owner sees it.
pub async fn close(user: &User, shift: &mut Shift, count: Count) -> laravel::Result<()> {
    let current = Shift::query()
        .filter(Shift::id.eq(shift.id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    if !current.is_open() {
        invalid!(shift => "Cette caisse est déjà clôturée.");
    }

    let expected = expected_amounts(&current).await?;
    let declared_total = count.cash_xaf + count.mobile_money_xaf + count.card_xaf;
    let discrepancy = declared_total - expected.total();
    let note = count
        .note
        .map(|note| note.trim().to_owned())
        .filter(|note| !note.is_empty());

    *shift = current;
    update!(shift {
        status: ShiftStatus::Closed,
        declared_cash_xaf: Some(count.cash_xaf),
        declared_mobile_money_xaf: Some(count.mobile_money_xaf),
        declared_card_xaf: Some(count.card_xaf),
        expected_cash_xaf: Some(expected.cash_xaf),
        expected_mobile_money_xaf: Some(expected.mobile_money_xaf),
        expected_card_xaf: Some(expected.card_xaf),
        discrepancy_xaf: Some(discrepancy),
        closing_note: note.clone(),
        closed_at: Some(Timestamp::now()),
    })
    .await?;

    if discrepancy != 0 {
        alerts::raise(
            user,
            Entry {
                organization_id: shift.organization_id,
                establishment_id: Some(shift.establishment_id),
                approved_by: None,
                action: "shift.discrepancy",
                entity_type: "shift",
                entity_id: shift.id,
                amount_xaf: Some(discrepancy),
                before: Some(json!({ "expected_total_xaf": expected.total() })),
                after: Some(json!({ "declared_total_xaf": declared_total })),
                reason: note,
            },
        )
        .await?;
    } else {
        SupervisionUpdated {
            organization_id: shift.organization_id,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}

struct Expected {
    cash_xaf: i64,
    mobile_money_xaf: i64,
    card_xaf: i64,
}

impl Expected {
    fn total(&self) -> i64 {
        self.cash_xaf + self.mobile_money_xaf + self.card_xaf
    }
}

/// The float plus what the till recorded, by payment family, with the money paid back on tabs.
/// A bill put on a tab is a credit, not money in the drawer, so it is left out.
async fn expected_amounts(shift: &Shift) -> laravel::Result<Expected> {
    let payments = Payment::query().filter(Payment::shift_id.eq(shift.id)).get().await?;
    let repayments = tabs::repayments_of(shift).await?;
    let total = |methods: &[PaymentMethod]| -> i64 {
        let paid: i64 = payments
            .iter()
            .filter(|payment| methods.contains(&payment.method))
            .map(|payment| payment.amount_xaf)
            .sum();
        let repaid: i64 = repayments
            .iter()
            .filter(|repayment| repayment.payment_method.is_some_and(|method| methods.contains(&method)))
            .map(|repayment| repayment.amount_xaf)
            .sum();
        paid + repaid
    };

    Ok(Expected {
        cash_xaf: shift.opening_float_xaf + total(&[PaymentMethod::Cash]),
        mobile_money_xaf: total(&[PaymentMethod::AirtelMoney, PaymentMethod::MoovMoney]),
        card_xaf: total(&[PaymentMethod::Card]),
    })
}
