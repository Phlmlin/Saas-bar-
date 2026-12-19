mod handle_inertia_requests;
mod tenancy;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use tenancy::{
    ensure_organization_access, ensure_organization_reachable, ensure_super_admin, ensure_tenant_user, tenant_context,
};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
