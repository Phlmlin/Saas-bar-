use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::{self, organizations, plans};
use crate::http::handlers::{
    audit_logs, catalog, current_establishment, customer_tabs, dashboard, establishments, home, orders, organization,
    pos, preparation, report_export, reports, session, shifts, stock, subscription, tables, terrain, users,
};
use crate::http::middleware::{
    ensure_organization_access, ensure_organization_reachable, ensure_super_admin, ensure_tenant_user,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    route.middleware(Authenticate).group(|route| {
        resource!(session::{destroy}).single();

        route.middleware(ensure_tenant_user).group(|route| {
            resource!(subscription::{show}).single();
            resource!(current_establishment::{update}).single();

            route.middleware(ensure_organization_reachable).group(|route| {
                // Left out of the read-only block: a till opened before expiry can still be closed.
                resource!(shifts::closure::{create, store}).single();
            });

            route.middleware(ensure_organization_access).group(|route| {
                resource!(dashboard::{show}).single();
                resource!(terrain::{show}).single();
                resource!(organization::{show, update}).single();
                resource!(establishments::{index, store, show, update});
                resource!(users::{index, create, store, show, update});
                resource!(users::pin::{update, destroy}).single();
                resource!(catalog::{show}).single();
                resource!(establishments::categories::{store, update, destroy}).shallow();
                resource!(establishments::products::{index, create, store, edit, update}).shallow();
                resource!(stock::{show}).single();
                resource!(establishments::stock_movements::{index});
                resource!(establishments::purchases::{create, store});
                resource!(establishments::losses::{create, store});
                resource!(establishments::inventories::{create, store});
                resource!(tables::{show}).single();
                resource!(establishments::tables::{index, store, update, destroy}).shallow();
                resource!(shifts::{index, show});
                resource!(establishments::shifts::{index, store});
                resource!(pos::{show}).single();
                resource!(establishments::orders::{store});
                resource!(orders::items::{store});
                resource!(orders::payments::{store});
                resource!(orders::bill_request::{store}).single();
                resource!(preparation::{show}).single();
                resource!(orders::preparation::{store}).single();
                resource!(orders::item_cancellations::{store});
                resource!(orders::discount::{update}).single();
                resource!(orders::cancellation::{store}).single();
                resource!(audit_logs::{index});
                resource!(customer_tabs::{show}).single();
                resource!(establishments::customer_tabs::{index, store, show, update}).shallow();
                resource!(customer_tabs::repayments::{store});
                resource!(reports::{show}).single();
                resource!(report_export::{show}).single();
            });
        });

        route.prefix("/admin").middleware(ensure_super_admin).group(|route| {
            route.get("/", admin::dashboard::show);
            resource!(organizations::{index, create, store});
            resource!(organizations::status::{update}).single();
            resource!(organizations::subscriptions::{create, store});
            resource!(plans::{index, store, update});
            route.get("/audit-logs", admin::audit_logs::index);
        });
    });

    route.fallback(async || laravel::abort(404));
}
