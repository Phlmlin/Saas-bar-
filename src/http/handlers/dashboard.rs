use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::alerts::ALERTS;
use crate::events::SupervisionUpdated;
use crate::http::handlers::current_establishment;
use crate::models::{
    AuditLog, Establishment, Order, OrderStatus, Payment, PaymentMethod, Role, Shift, ShiftStatus, TabTransaction,
    TabTransactionType, User,
};

/// The day's figures, worked out by the server from what the tills recorded.
#[derive(Serialize)]
struct Indicators {
    /// Payments recorded since midnight, tabs excluded, plus money paid back on tabs: what was
    /// actually received.
    revenue_today_xaf: i64,
    /// The sum of the gaps of the tills closed since midnight (negative: money missing).
    discrepancy_today_xaf: i64,
    closings_today: u64,
    open_orders: u64,
    alerts_today: u64,
}

#[derive(Serialize)]
struct Alert {
    id: i64,
    action: String,
    establishment: Option<String>,
    user: Option<String>,
    amount_xaf: Option<i64>,
    reason: Option<String>,
    created_at: Timestamp,
}

/// The owner's supervision: today's figures and the latest alerts, for one site or all of them,
/// refreshed live as the tills record sales, closings and alerts.
pub async fn show(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    laravel::abort_unless(matches!(user.role, Role::Owner | Role::Manager), 403)?;
    let Some(organization_id) = user.organization_id else {
        laravel::abort!(403);
    };

    let sites: Vec<Establishment> = match current_establishment::selected(&user, &session).await? {
        Some(site) => vec![site],
        None => {
            Establishment::query()
                .filter(Establishment::visible_to(&user))
                .get()
                .await?
        }
    };
    let names: HashMap<i64, String> = sites.iter().map(|site| (site.id, site.name.clone())).collect();
    let ids: Vec<i64> = sites.iter().map(|site| site.id).collect();
    let supervision = inertia::on(&SupervisionUpdated { organization_id })?;

    let indicator_ids = ids.clone();
    Ok(inertia::render(
        "Dashboard",
        props! {
            "indicators" => inertia::lazy(async move || indicators_of(indicator_ids).await).live(supervision.clone()),
            "alerts" => inertia::lazy(async move || alerts_of(ids, names).await).live(supervision),
        },
    ))
}

fn midnight() -> laravel::Result<Timestamp> {
    Ok(laravel::now().in_tz("Africa/Libreville")?.start_of_day()?.timestamp())
}

async fn indicators_of(sites: Vec<i64>) -> laravel::Result<Indicators> {
    let since = midnight()?;

    let revenue_today_xaf = Payment::query()
        .filter(Payment::establishment_id.is_in(sites.clone()))
        .filter(Payment::method.ne(PaymentMethod::Tab))
        .filter(Payment::created_at.ge(since))
        .get()
        .await?
        .iter()
        .map(|payment| payment.amount_xaf)
        .sum::<i64>()
        + TabTransaction::query()
            .filter(TabTransaction::establishment_id.is_in(sites.clone()))
            .filter(TabTransaction::kind.eq(TabTransactionType::Repayment))
            .filter(TabTransaction::created_at.ge(since))
            .get()
            .await?
            .iter()
            .map(|repayment| repayment.amount_xaf)
            .sum::<i64>();
    let closings = Shift::query()
        .filter(Shift::establishment_id.is_in(sites.clone()))
        .filter(Shift::status.eq(ShiftStatus::Closed))
        .filter(Shift::closed_at.ge(since))
        .get()
        .await?;
    let open_orders = Order::query()
        .filter(Order::establishment_id.is_in(sites.clone()))
        .filter(Order::status.is_in([
            OrderStatus::Open,
            OrderStatus::Sent,
            OrderStatus::Ready,
            OrderStatus::Served,
        ]))
        .count()
        .await?;
    let alerts_today = AuditLog::query()
        .filter(AuditLog::establishment_id.is_in(sites))
        .filter(AuditLog::action.is_in(ALERTS))
        .filter(AuditLog::created_at.ge(since))
        .count()
        .await?;

    Ok(Indicators {
        revenue_today_xaf,
        discrepancy_today_xaf: closings.iter().filter_map(|shift| shift.discrepancy_xaf).sum(),
        closings_today: closings.len() as u64,
        open_orders,
        alerts_today,
    })
}

const RECENT_ALERTS: u64 = 10;

async fn alerts_of(sites: Vec<i64>, names: HashMap<i64, String>) -> laravel::Result<Vec<Alert>> {
    let logs = AuditLog::query()
        .filter(AuditLog::establishment_id.is_in(sites))
        .filter(AuditLog::action.is_in(ALERTS))
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc())
        .limit(RECENT_ALERTS)
        .get()
        .await?;
    let user_ids: Vec<i64> = logs.iter().map(|log| log.user_id).collect();
    let staff: HashMap<i64, String> = User::query()
        .filter(User::id.is_in(user_ids))
        .get()
        .await?
        .into_iter()
        .map(|member| (member.id, member.name))
        .collect();

    Ok(logs
        .into_iter()
        .map(|log| Alert {
            id: log.id,
            establishment: log.establishment_id.and_then(|id| names.get(&id).cloned()),
            user: staff.get(&log.user_id).cloned(),
            action: log.action,
            amount_xaf: log.amount_xaf,
            reason: log.reason,
            created_at: log.created_at,
        })
        .collect())
}
