//! Financial reports over a period, by day and by site, in Gabon's time. Every figure is summed by
//! PostgreSQL from the append-only records (payments, tab transactions, closed tills), so the
//! report and its CSV export always agree with the tills.

use std::collections::BTreeMap;

use laravel::db;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

pub const TIMEZONE: &str = "Africa/Libreville";

/// The longest period one report covers.
pub const MAX_DAYS: i32 = 366;

/// The figures of one day, one site, or the whole period. Amounts are whole FCFA.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Figures {
    /// Bills paid during the period.
    pub tickets: i64,
    pub cash_xaf: i64,
    pub mobile_money_xaf: i64,
    pub card_xaf: i64,
    /// Bills put on customers' tabs: sold, but not received yet.
    pub tab_xaf: i64,
    /// Money customers paid back on their tabs.
    pub repayments_xaf: i64,
    /// Discounts granted on the bills paid during the period.
    pub discounts_xaf: i64,
    /// The sum of the gaps of the tills closed during the period (negative: money missing).
    pub discrepancy_xaf: i64,
    pub closings: i64,
}

impl Figures {
    /// What was sold, whatever the payment: cash, mobile money, card and tabs.
    pub fn sales_xaf(&self) -> i64 {
        self.cash_xaf + self.mobile_money_xaf + self.card_xaf + self.tab_xaf
    }

    /// What actually came in: cash, mobile money and card, with tab repayments.
    pub fn received_xaf(&self) -> i64 {
        self.cash_xaf + self.mobile_money_xaf + self.card_xaf + self.repayments_xaf
    }

    fn add(&mut self, other: &Figures) {
        self.tickets += other.tickets;
        self.cash_xaf += other.cash_xaf;
        self.mobile_money_xaf += other.mobile_money_xaf;
        self.card_xaf += other.card_xaf;
        self.tab_xaf += other.tab_xaf;
        self.repayments_xaf += other.repayments_xaf;
        self.discounts_xaf += other.discounts_xaf;
        self.discrepancy_xaf += other.discrepancy_xaf;
        self.closings += other.closings;
    }
}

/// The report: one line per day and site that had activity.
pub struct Report {
    pub lines: BTreeMap<(String, i64), Figures>,
}

impl Report {
    pub fn by_day(&self) -> BTreeMap<String, Figures> {
        let mut days: BTreeMap<String, Figures> = BTreeMap::new();
        for ((day, _), figures) in &self.lines {
            days.entry(day.clone()).or_default().add(figures);
        }
        days
    }

    pub fn by_site(&self) -> BTreeMap<i64, Figures> {
        let mut sites: BTreeMap<i64, Figures> = BTreeMap::new();
        for ((_, site), figures) in &self.lines {
            sites.entry(*site).or_default().add(figures);
        }
        sites
    }

    pub fn totals(&self) -> Figures {
        let mut totals = Figures::default();
        for figures in self.lines.values() {
            totals.add(figures);
        }
        totals
    }
}

#[derive(db::FromRow)]
struct Row {
    day: String,
    establishment_id: i64,
    kind: String,
    amount: i64,
    count: i64,
}

/// The figures of `sites` from `from` to `to`, both days included.
pub async fn report(sites: &[i64], from: Date, to: Date) -> laravel::Result<Report> {
    let mut lines: BTreeMap<(String, i64), Figures> = BTreeMap::new();
    if sites.is_empty() {
        return Ok(Report { lines });
    }
    let start = start_of(from)?;
    let end = start_of(to.tomorrow()?)?;

    let payments: Vec<Row> = db::query!(
        "SELECT to_char(created_at AT TIME ZONE 'Africa/Libreville', 'YYYY-MM-DD') AS day, establishment_id,
                method::text AS kind, SUM(amount_xaf)::bigint AS amount, 0::bigint AS count
         FROM payments
         WHERE establishment_id IN ({...sites}) AND created_at >= {start} AND created_at < {end}
         GROUP BY 1, 2, 3"
    )
    .select_as()
    .await?;
    // A bill is counted, and its discount taken, on the day it was paid.
    let bills: Vec<Row> = db::query!(
        "SELECT to_char(paid.paid_at AT TIME ZONE 'Africa/Libreville', 'YYYY-MM-DD') AS day, orders.establishment_id,
                'bills' AS kind, SUM(orders.discount_xaf)::bigint AS amount, COUNT(*)::bigint AS count
         FROM orders
         JOIN (SELECT order_id, MIN(created_at) AS paid_at FROM payments GROUP BY order_id) AS paid
           ON paid.order_id = orders.id
         WHERE orders.establishment_id IN ({...sites}) AND paid.paid_at >= {start} AND paid.paid_at < {end}
         GROUP BY 1, 2"
    )
    .select_as()
    .await?;
    let repayments: Vec<Row> = db::query!(
        "SELECT to_char(created_at AT TIME ZONE 'Africa/Libreville', 'YYYY-MM-DD') AS day, establishment_id,
                'repayments' AS kind, SUM(amount_xaf)::bigint AS amount, 0::bigint AS count
         FROM tab_transactions
         WHERE type = 'repayment' AND establishment_id IN ({...sites})
           AND created_at >= {start} AND created_at < {end}
         GROUP BY 1, 2"
    )
    .select_as()
    .await?;
    let closings: Vec<Row> = db::query!(
        "SELECT to_char(closed_at AT TIME ZONE 'Africa/Libreville', 'YYYY-MM-DD') AS day, establishment_id,
                'closings' AS kind, COALESCE(SUM(discrepancy_xaf), 0)::bigint AS amount, COUNT(*)::bigint AS count
         FROM shifts
         WHERE status = 'closed' AND establishment_id IN ({...sites})
           AND closed_at >= {start} AND closed_at < {end}
         GROUP BY 1, 2"
    )
    .select_as()
    .await?;

    for row in payments.into_iter().chain(bills).chain(repayments).chain(closings) {
        let figures = lines.entry((row.day, row.establishment_id)).or_default();
        match row.kind.as_str() {
            "cash" => figures.cash_xaf += row.amount,
            "airtel_money" | "moov_money" => figures.mobile_money_xaf += row.amount,
            "card" => figures.card_xaf += row.amount,
            "tab" => figures.tab_xaf += row.amount,
            "bills" => {
                figures.tickets += row.count;
                figures.discounts_xaf += row.amount;
            }
            "repayments" => figures.repayments_xaf += row.amount,
            "closings" => {
                figures.closings += row.count;
                figures.discrepancy_xaf += row.amount;
            }
            _ => {}
        }
    }

    Ok(Report { lines })
}

/// One product line in the top products ranking over a period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, db::FromRow)]
pub struct TopProduct {
    pub name: String,
    pub quantity: i64,
    pub revenue_xaf: i64,
}

/// The best-selling products of `sites` over bills paid from `from` to `to`, excluding cancelled lines.
pub async fn top_products(sites: &[i64], from: Date, to: Date, limit: i64) -> laravel::Result<Vec<TopProduct>> {
    if sites.is_empty() || limit <= 0 {
        return Ok(Vec::new());
    }
    let start = start_of(from)?;
    let end = start_of(to.tomorrow()?)?;

    db::query!(
        "SELECT products.name AS name,
                SUM(order_items.quantity)::bigint AS quantity,
                SUM(order_items.total_xaf)::bigint AS revenue_xaf
         FROM order_items
         JOIN orders ON orders.id = order_items.order_id
         JOIN (SELECT order_id, MIN(created_at) AS paid_at FROM payments GROUP BY order_id) AS paid
           ON paid.order_id = orders.id
         JOIN products ON products.id = order_items.product_id
         WHERE orders.establishment_id IN ({...sites})
           AND paid.paid_at >= {start}
           AND paid.paid_at < {end}
           AND order_items.prep_status <> 'cancelled'
         GROUP BY products.name
         ORDER BY revenue_xaf DESC, quantity DESC, products.name ASC
         LIMIT {limit}"
    )
    .select_as()
    .await
}

/// Today in Gabon.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIMEZONE)?.date())
}

fn start_of(day: Date) -> laravel::Result<Timestamp> {
    Ok(day.in_tz(TIMEZONE)?.start_of_day()?.timestamp())
}
