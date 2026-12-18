use app::models::{Establishment, Organization, OrganizationStatus, Role, User};
use laravel::model::create;

/// One client of the platform: an organization with one bar and its owner.
pub struct Tenant {
    pub organization: Organization,
    pub establishment: Establishment,
    pub owner: User,
}

pub async fn tenant() -> laravel::Result<Tenant> {
    tenant_with_status(OrganizationStatus::Active).await
}

pub async fn tenant_with_status(status: OrganizationStatus) -> laravel::Result<Tenant> {
    let organization = Organization::factory()
        .status(status)
        .max_establishments(3)
        .create()
        .await?;
    let establishment = establishment_of(&organization).await?;
    let owner = User::factory().owner_of(&organization).create().await?;

    Ok(Tenant {
        organization,
        establishment,
        owner,
    })
}

pub async fn establishment_of(organization: &Organization) -> laravel::Result<Establishment> {
    create!(Establishment::factory() {
        organization: organization,
    })
    .await
}

pub async fn staff(establishment: &Establishment, role: Role) -> laravel::Result<User> {
    User::factory().working_at(establishment, role).create().await
}
