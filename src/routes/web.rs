use laravel::auth::Authenticate;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::organizations;
use crate::http::handlers::{establishments, organization, session, subscription, users, welcome};
use crate::http::middleware::{ensure_organization_access, ensure_super_admin, ensure_tenant_user};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(Authenticate).group(|route| {
        resource!(session::{destroy}).single();

        route.middleware(ensure_tenant_user).group(|route| {
            resource!(subscription::{show}).single();

            route.middleware(ensure_organization_access).group(|route| {
                resource!(organization::{show, update}).single();
                resource!(establishments::{index, store, show, update});
                resource!(users::{index, show, update});
            });
        });

        route.prefix("/admin").middleware(ensure_super_admin).group(|route| {
            resource!(organizations::{index});
            resource!(organizations::subscriptions::{store});
        });
    });

    route.fallback(async || laravel::abort(404));
}
