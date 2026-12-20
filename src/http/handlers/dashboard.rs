use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::alerts::ALERTS;
use crate::actions::reports::{self, TIMEZONE, TopProduct};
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

#[derive(Serialize)]
struct DailyPoint {
    day: String,
    label: String,
    sales_xaf: i64,
    received_xaf: i64,
    tickets: i64,
}

#[derive(Serialize, Default)]
struct PaymentBreakdown {
    cash_xaf: i64,
    airtel_money_xaf: i64,
    moov_money_xaf: i64,
    card_xaf: i64,
    tab_xaf: i64,
    repayments_xaf: i64,
}

#[derive(Serialize)]
struct Overview {
    daily_sales: Vec<DailyPoint>,
    payment_today: PaymentBreakdown,
    payment_7d: PaymentBreakdown,
    top_products: Vec<TopProduct>,
    low_stock_count: u64,
    credit_balance_xaf: i64,
    open_shifts: u64,
    total_sites: u64,
    previous_day_revenue_xaf: i64,
}

/// The owner's supervision: today's figures, 7-day real trends and the latest alerts, for one site
/// or all of them, refreshed live as the tills record sales, closings and alerts.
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
    let overview_ids = ids.clone();
    Ok(inertia::render(
        "Dashboard",
        props! {
            "indicators" => inertia::lazy(async move || indicators_of(indicator_ids).await).live(supervision.clone()),
            "alerts" => inertia::lazy(async move || alerts_of(ids, names).await).live(supervision.clone()),
            "overview" => inertia::lazy(async move || overview_of(overview_ids).await).live(supervision),
        },
    ))
}

fn midnight() -> laravel::Result<Timestamp> {
    Ok(laravel::now().in_tz(TIMEZONE)?.start_of_day()?.timestamp())
}

fn day_start(day: Date) -> laravel::Result<Timestamp> {
    Ok(day.in_tz(TIMEZONE)?.start_of_day()?.timestamp())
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

async fn overview_of(sites: Vec<i64>) -> laravel::Result<Overview> {
    let total_sites = sites.len() as u64;
    if sites.is_empty() {
        return Ok(Overview {
            daily_sales: Vec::new(),
            payment_today: PaymentBreakdown::default(),
            payment_7d: PaymentBreakdown::default(),
            top_products: Vec::new(),
            low_stock_count: 0,
            credit_balance_xaf: 0,
            open_shifts: 0,
            total_sites,
            previous_day_revenue_xaf: 0,
        });
    }

    let today = reports::today()?;
    let from = today.checked_sub(6.days())?;
    let report = reports::report(&sites, from, today).await?;
    let by_day = report.by_day();

    let mut daily_sales = Vec::with_capacity(7);
    let mut cursor = from;
    for _ in 0..7 {
        let key = cursor.to_string();
        let figures = by_day.get(&key).cloned().unwrap_or_default();
        daily_sales.push(DailyPoint {
            label: cursor.format("%d/%m"),
            day: key,
            sales_xaf: figures.sales_xaf(),
            received_xaf: figures.received_xaf(),
            tickets: figures.tickets,
        });
        cursor = cursor.tomorrow()?;
    }

    let previous_day_revenue_xaf = if daily_sales.len() >= 2 {
        daily_sales[daily_sales.len() - 2].received_xaf
    } else {
        0
    };

    let end = day_start(today.tomorrow()?)?;
    let payment_today = breakdown_between(&sites, day_start(today)?, end).await?;
    let payment_7d = breakdown_between(&sites, day_start(from)?, end).await?;
    let top_products = reports::top_products(&sites, from, today, 5).await?;

    let low_stock_count = db::query!(
        "SELECT COUNT(*)::bigint AS count
         FROM products
         WHERE establishment_id IN ({...sites})
           AND is_active = true
           AND alert_threshold > 0
           AND stock_quantity <= alert_threshold"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0)
    .max(0) as u64;

    let credit_balance_xaf = db::query!(
        "SELECT COALESCE(SUM(current_balance_xaf), 0)::bigint AS total
         FROM customer_tabs
         WHERE establishment_id IN ({...sites}) AND is_active = true"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let open_shifts = Shift::query()
        .filter(Shift::establishment_id.is_in(sites))
        .filter(Shift::status.eq(ShiftStatus::Open))
        .count()
        .await?;

    Ok(Overview {
        daily_sales,
        payment_today,
        payment_7d,
        top_products,
        low_stock_count,
        credit_balance_xaf,
        open_shifts,
        total_sites,
        previous_day_revenue_xaf,
    })
}

#[derive(db::FromRow)]
struct MethodSum {
    method: String,
    amount: i64,
}

async fn breakdown_between(sites: &[i64], start: Timestamp, end: Timestamp) -> laravel::Result<PaymentBreakdown> {
    let rows: Vec<MethodSum> = db::query!(
        "SELECT method::text AS method, SUM(amount_xaf)::bigint AS amount
         FROM payments
         WHERE establishment_id IN ({...sites}) AND created_at >= {start} AND created_at < {end}
         GROUP BY method"
    )
    .select_as()
    .await?;

    let repayments_xaf = db::query!(
        "SELECT COALESCE(SUM(amount_xaf), 0)::bigint AS total
         FROM tab_transactions
         WHERE type = 'repayment'
           AND establishment_id IN ({...sites})
           AND created_at >= {start}
           AND created_at < {end}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let mut breakdown = PaymentBreakdown {
        repayments_xaf,
        ..PaymentBreakdown::default()
    };
    for row in rows {
        match row.method.as_str() {
            "cash" => breakdown.cash_xaf = row.amount,
            "airtel_money" => breakdown.airtel_money_xaf = row.amount,
            "moov_money" => breakdown.moov_money_xaf = row.amount,
            "card" => breakdown.card_xaf = row.amount,
            "tab" => breakdown.tab_xaf = row.amount,
            _ => {}
        }
    }

    Ok(breakdown)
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
