use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Role, User};

pub fn routes(channel: &mut Channels) {
    channel.private("establishments.{establishment}.service", service);
    channel.private("organizations.{organization}.supervision", supervision);
}

async fn supervision(Params(organization_id): Params<i64>, Authenticated(user): Authenticated<User>) -> bool {
    supervises(&user, organization_id)
}

/// The dashboard of an organization is followed by its owners and managers.
pub fn supervises(user: &User, organization_id: i64) -> bool {
    user.is_active && matches!(user.role, Role::Owner | Role::Manager) && user.organization_id == Some(organization_id)
}

async fn service(Params(establishment_id): Params<i64>, Authenticated(user): Authenticated<User>) -> bool {
    follows_service(&user, establishment_id)
}

/// The live service of a bar is followed by the active staff attached to it. The broadcast only
/// names the site, and each screen then reloads what its own user may see.
pub fn follows_service(user: &User, establishment_id: i64) -> bool {
    user.is_active && user.role.is_local() && user.establishment_id == Some(establishment_id)
}
