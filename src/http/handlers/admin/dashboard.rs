use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::{Organization, OrganizationStatus};

#[derive(Serialize)]
struct StatusCount {
    status: OrganizationStatus,
    count: u64,
}

pub async fn show() -> laravel::Result<Page> {
    let mut statuses = Vec::new();
    for status in [
        OrganizationStatus::Trial,
        OrganizationStatus::Active,
        OrganizationStatus::GracePeriod,
        OrganizationStatus::ReadOnly,
        OrganizationStatus::Suspended,
    ] {
        let count = Organization::query()
            .filter(Organization::status.eq(status))
            .count()
            .await?;
        statuses.push(StatusCount { status, count });
    }

    Ok(inertia::render("Admin/Dashboard", props! { statuses }))
}
