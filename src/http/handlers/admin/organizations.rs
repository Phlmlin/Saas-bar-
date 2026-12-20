pub mod status;
pub mod subscriptions;

use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::admin::{self, CreateOrganization};
use crate::models::{Organization, OrganizationStatus, Subscription, User};

#[derive(db::FromRow)]
struct CountRow {
    organization_id: i64,
    used: i64,
}

#[derive(Serialize)]
struct SubscriptionSummary {
    plan_name: String,
    ends_at: Timestamp,
}

#[derive(Serialize)]
struct OrganizationRow {
    id: i64,
    name: String,
    owner_name: String,
    phone: Option<String>,
    email: Option<String>,
    status: OrganizationStatus,
    max_establishments: i32,
    establishments_used: i64,
    subscription: Option<SubscriptionSummary>,
}

pub async fn index() -> laravel::Result<Page> {
    let organizations = Organization::query()
        .order_by(Organization::name.asc())
        .order_by(Organization::id.asc())
        .get()
        .await?;

    let counts: HashMap<i64, i64> = db::query!(
        "SELECT organization_id, COUNT(*)::bigint AS used
         FROM establishments
         GROUP BY organization_id"
    )
    .select_as::<CountRow>()
    .await?
    .into_iter()
    .map(|row| (row.organization_id, row.used))
    .collect();

    let mut subscriptions: HashMap<i64, SubscriptionSummary> = HashMap::new();
    for subscription in Subscription::query()
        .with(Subscription::plan)
        .order_by(Subscription::ends_at.desc())
        .order_by(Subscription::id.desc())
        .get()
        .await?
    {
        subscriptions
            .entry(subscription.organization_id)
            .or_insert_with(|| SubscriptionSummary {
                plan_name: subscription
                    .plan
                    .try_loaded()
                    .map(|plan| plan.name.clone())
                    .unwrap_or_else(|| "Forfait".to_owned()),
                ends_at: subscription.ends_at,
            });
    }

    let rows: Vec<OrganizationRow> = organizations
        .into_iter()
        .map(|organization| OrganizationRow {
            establishments_used: counts.get(&organization.id).copied().unwrap_or(0),
            subscription: subscriptions.remove(&organization.id),
            id: organization.id,
            name: organization.name,
            owner_name: organization.owner_name,
            phone: organization.phone,
            email: organization.email,
            status: organization.status,
            max_establishments: organization.max_establishments,
        })
        .collect();

    Ok(inertia::render(
        "Admin/Organizations/Index",
        props! { "organizations" => rows },
    ))
}

pub async fn create() -> Page {
    inertia::render("Admin/Organizations/Create", ())
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    Valid(input): Valid<CreateOrganization>,
) -> laravel::Result<Redirect> {
    let organization = admin::create_organization(&admin, input).await?;

    Ok(redirect!(index).with(
        "status",
        format!(
            "Organisation « {} » créée avec son compte propriétaire.",
            organization.name
        ),
    ))
}
