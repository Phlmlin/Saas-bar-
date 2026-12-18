use laravel::auth::Auth;
use laravel::http::{Method, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::http::handlers::subscription;
use crate::models::{Organization, User};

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

    Ok(next.run(request).await)
}
