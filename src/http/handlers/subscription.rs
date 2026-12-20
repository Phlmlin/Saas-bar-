use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Organization, Subscription, User};

/// Stays reachable when the organization is read-only or suspended, so the owner can see why.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let Some(organization_id) = user.organization_id else {
        laravel::abort!(404);
    };
    let organization = Organization::find_or_fail(organization_id).await?;
    if !user.is_owner() && !organization.is_suspended() {
        laravel::abort!(403, "Seul le propriétaire peut consulter l'abonnement.");
    }
    let subscription = Subscription::query()
        .filter(Subscription::organization_id.eq(organization_id))
        .with(Subscription::plan)
        .order_by(Subscription::ends_at.desc())
        .first()
        .await?;

    Ok(inertia::render(
        "Subscription/Show",
        props! {
            "organization_status" => organization.status,
            subscription,
        },
    ))
}
