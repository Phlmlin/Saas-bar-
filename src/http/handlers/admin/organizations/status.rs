use laravel::prelude::*;

use crate::actions::admin::{self, ChangeOrganizationStatus};
use crate::http::handlers::admin::organizations;
use crate::models::{Organization, OrganizationStatus, User};

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut organization: Organization,
    Valid(input): Valid<ChangeOrganizationStatus>,
) -> laravel::Result<Redirect> {
    let status = input.status;
    admin::change_status(&admin, &mut organization, input).await?;

    let message = format!("Statut de {} mis à jour : {}.", organization.name, status_label(status));

    Ok(redirect!(organizations::index).with("status", message))
}

fn status_label(status: OrganizationStatus) -> &'static str {
    match status {
        OrganizationStatus::Trial => "Essai",
        OrganizationStatus::Active => "Actif",
        OrganizationStatus::GracePeriod => "Période de grâce",
        OrganizationStatus::ReadOnly => "Lecture seule",
        OrganizationStatus::Suspended => "Suspendu",
    }
}
