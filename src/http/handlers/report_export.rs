use laravel::http::Download;
use laravel::prelude::*;

use crate::actions::reports::{self, Figures};
use crate::http::handlers::reports::{ReportPeriod, bounds, sites_of};
use crate::models::User;

const HEADER: [&str; 13] = [
    "Date",
    "Établissement",
    "Tickets",
    "Espèces",
    "Mobile money",
    "Carte",
    "Ardoise (ventes)",
    "Ventes",
    "Remboursements d'ardoise",
    "Encaissé",
    "Remises",
    "Écarts de caisse",
    "Clôtures",
];

/// The report as a CSV file for a spreadsheet: one line per day and site, then the total.
/// Semicolons and a byte order mark let a French Excel open it as it is.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(period): Query<ReportPeriod>,
) -> laravel::Result<Download> {
    let (from, to) = bounds(&period)?;
    let (sites, _) = sites_of(&user, &session).await?;
    let ids: Vec<i64> = sites.iter().map(|site| site.id).collect();
    let report = reports::report(&ids, from, to).await?;

    let mut csv = String::from("\u{feff}");
    push_row(&mut csv, HEADER.iter().map(|cell| (*cell).to_owned()));
    for ((day, site_id), figures) in &report.lines {
        let name = sites
            .iter()
            .find(|site| site.id == *site_id)
            .map(|site| site.name.clone())
            .unwrap_or_default();
        push_row(&mut csv, cells(day.clone(), name, figures));
    }
    push_row(&mut csv, cells("Total".to_owned(), String::new(), &report.totals()));

    Ok(Download::new(format!("bilan-{from}-au-{to}.csv"), csv))
}

fn cells(day: String, site: String, figures: &Figures) -> impl Iterator<Item = String> {
    [day, site].into_iter().chain(
        [
            figures.tickets,
            figures.cash_xaf,
            figures.mobile_money_xaf,
            figures.card_xaf,
            figures.tab_xaf,
            figures.sales_xaf(),
            figures.repayments_xaf,
            figures.received_xaf(),
            figures.discounts_xaf,
            figures.discrepancy_xaf,
            figures.closings,
        ]
        .map(|amount| amount.to_string()),
    )
}

fn push_row(csv: &mut String, cells: impl Iterator<Item = String>) {
    let row: Vec<String> = cells.map(|cell| escape(&cell)).collect();
    csv.push_str(&row.join(";"));
    csv.push_str("\r\n");
}

/// Quotes a cell holding a separator or a quote, and defuses spreadsheet formulas in names.
fn escape(cell: &str) -> String {
    let cell = if cell.starts_with(['=', '+', '-', '@']) && cell.parse::<i64>().is_err() {
        format!("'{cell}")
    } else {
        cell.to_owned()
    };
    if cell.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell
    }
}
