use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::reports::{self, Figures, MAX_DAYS};
use crate::http::handlers::current_establishment;
use crate::models::{Establishment, Role, User};

/// The period of a report, both days included. Without one, the current month so far.
#[laravel::query]
pub struct ReportPeriod {
    pub from: Option<Date>,
    pub to: Option<Date>,
}

/// One line of the report as the page shows it.
#[derive(Serialize)]
struct Line {
    label: String,
    #[serde(flatten)]
    figures: Figures,
    sales_xaf: i64,
    received_xaf: i64,
}

impl Line {
    fn new(label: String, figures: Figures) -> Self {
        Line {
            label,
            sales_xaf: figures.sales_xaf(),
            received_xaf: figures.received_xaf(),
            figures,
        }
    }
}

/// The owner's financial report over a period, for the chosen site or all of them; a manager's,
/// for their own site.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(period): Query<ReportPeriod>,
) -> laravel::Result<Page> {
    let (from, to) = bounds(&period)?;
    let (sites, site) = sites_of(&user, &session).await?;
    let ids: Vec<i64> = sites.iter().map(|site| site.id).collect();
    let report = reports::report(&ids, from, to).await?;

    let days: Vec<Line> = report
        .by_day()
        .into_iter()
        .rev()
        .map(|(day, figures)| Line::new(day, figures))
        .collect();
    let by_site = report.by_site();
    let site_lines: Vec<Line> = sites
        .iter()
        .map(|site| Line::new(site.name.clone(), by_site.get(&site.id).cloned().unwrap_or_default()))
        .collect();
    let totals = Line::new("Total".to_owned(), report.totals());
    let top_products = reports::top_products(&ids, from, to, 10).await?;

    Ok(inertia::render(
        "Reports/Show",
        props! {
            "from" => from.to_string(),
            "to" => to.to_string(),
            "today" => reports::today()?.to_string(),
            "site" => site.map(|site| site.name),
            days,
            "sites" => site_lines,
            totals,
            top_products,
            "max_days" => MAX_DAYS,
        },
    ))
}

/// The asked period, kept within today and `MAX_DAYS`.
pub fn bounds(period: &ReportPeriod) -> laravel::Result<(Date, Date)> {
    let today = reports::today()?;
    let to = period.to.unwrap_or(today).min(today);
    let from = period.from.unwrap_or(to.first_of_month()).min(to);
    let earliest = to.checked_sub((MAX_DAYS - 1).days())?;

    Ok((from.max(earliest), to))
}

/// The sites in the report: the one chosen in the header, else every site the user runs.
pub async fn sites_of(user: &User, session: &Session) -> laravel::Result<(Vec<Establishment>, Option<Establishment>)> {
    laravel::abort_unless(matches!(user.role, Role::Owner | Role::Manager), 403)?;

    Ok(match current_establishment::selected(user, session).await? {
        Some(site) => (vec![site.clone()], Some(site)),
        None => (
            Establishment::query()
                .filter(Establishment::visible_to(user))
                .order_by(Establishment::name.asc())
                .get()
                .await?,
            None,
        ),
    })
}
