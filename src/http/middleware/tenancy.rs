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
    let Some(organization_id) = auth.user().await?.and_then(|user| user.organization_id) else {
        laravel::abort!(403);
    };
    let organization = Organization::find_or_fail(organization_id).await?;

    let reads = matches!(*request.method(), Method::GET | Method::HEAD);

    if organization.is_suspended() {
        // A page visit lands on the subscription page, which explains the suspension.
        if reads && !request.wants_json() {
            return Ok(redirect!(subscription::show).into_response());
        }
        laravel::abort!(403, "Ce compte est suspendu. Contactez Digital Green.");
    }

    if !reads && !organization.accepts_writes() {
        laravel::abort!(403, "Votre abonnement a expiré : le compte est en lecture seule.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn ensure_super_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;

    laravel::abort_unless(user.is_some_and(|user| user.is_active && user.is_super_admin()), 403)?;
    tenancy::enter_platform_scope().await?;

    Ok(next.run(request).await)
}
