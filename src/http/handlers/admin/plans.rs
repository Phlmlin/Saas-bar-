use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::admin::{self, SavePlan};
use crate::models::{Plan, User};

pub async fn index() -> laravel::Result<Page> {
    let plans = Plan::query()
        .order_by(Plan::price_monthly_xaf.asc())
        .order_by(Plan::id.asc())
        .get()
        .await?;

    Ok(inertia::render("Admin/Plans/Index", props! { plans }))
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    Valid(input): Valid<SavePlan>,
) -> laravel::Result<Redirect> {
    let plan = admin::create_plan(&admin, input).await?;

    Ok(redirect!(index).with("status", format!("Forfait « {} » créé.", plan.name)))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut plan: Plan,
    Valid(input): Valid<SavePlan>,
) -> laravel::Result<Redirect> {
    admin::update_plan(&admin, &mut plan, input).await?;

    Ok(redirect!(index).with("status", format!("Forfait « {} » mis à jour.", plan.name)))
}
