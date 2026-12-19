use laravel::auth::Auth;
use laravel::db;
use laravel::http::{Method, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::actions::tenancy;
use crate::http::handlers::subscription;
use crate::models::{Organization, User};

/// Runs the rest of the request in one transaction that carries the user's tenant, which row level
/// security filters every query by. A server error rolls the request's writes back.
#[middleware]
pub async fn tenant_context(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let mut transaction = db::begin().await?;

    let response = transaction
        .scope(async |_| {
            tenancy::set_context(user.as_ref()).await?;
            Ok(next.run(request).await)
        })
        .await?;

    if response.status().is_server_error() {
        transaction.rollback().await?;
    } else {
        transaction.commit().await?;
    }

    Ok(response)
}

/// Lets through only active staff accounts that belong to an organization.
#[middleware]
pub async fn ensure_tenant_user(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    laravel::abort_unless(
        user.is_some_and(|user| user.is_active && user.organization_id.is_some()),
        403,
    )?;

    Ok(next.run(request).await)
}

/// Blocks a suspended organization entirely, and every write once it is read-only.
#[middleware]
pub async fn ensure_organization_access(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let organization = match reachable_organization(&auth, &request).await? {
        Ok(organization) => organization,
        Err(response) => return Ok(response),
    };

    if !reads(&request) && !organization.accepts_writes() {
        laravel::abort!(403, "Votre abonnement a expiré : le compte est en lecture seule.");
    }

    Ok(next.run(request).await)
}

/// Blocks a suspended organization only. A read-only account still closes the till it opened
/// before expiring, so the cash in the drawer is never left uncounted.
#[middleware]
pub async fn ensure_organization_reachable(
    auth: Auth<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Err(response) = reachable_organization(&auth, &request).await? {
        return Ok(response);
    }

    Ok(next.run(request).await)
}

/// The user's organization, unless it is suspended: a page visit then lands on the subscription
/// page, which explains the suspension, and anything else is refused.
async fn reachable_organization(
    auth: &Auth<User>,
    request: &Request,
) -> laravel::Result<Result<Organization, Response>> {
    let Some(organization_id) = auth.user().await?.and_then(|user| user.organization_id) else {
        laravel::abort!(403);
    };
    let organization = Organization::find_or_fail(organization_id).await?;

    if organization.is_suspended() {
        if reads(request) && !request.wants_json() {
            return Ok(Err(redirect!(subscription::show).into_response()));
        }
        laravel::abort!(403, "Ce compte est suspendu. Contactez Digital Green.");
    }

    Ok(Ok(organization))
}

fn reads(request: &Request) -> bool {
    matches!(*request.method(), Method::GET | Method::HEAD)
}

#[middleware]
pub async fn ensure_super_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    laravel::abort_unless(user.is_some_and(|user| user.is_active && user.is_super_admin()), 403)?;
    tenancy::enter_platform_scope().await?;

    Ok(next.run(request).await)
}
