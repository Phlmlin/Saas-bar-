//! Fixtures are written as the table owner: tests run as the runtime role, which row level
//! security would stop from creating another tenant's rows.

use app::models::{Establishment, Organization, OrganizationStatus, Plan, Role, User};
use app::testing::as_owner;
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
    as_owner(async || {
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
    })
    .await
}

pub async fn establishment_of(organization: &Organization) -> laravel::Result<Establishment> {
    as_owner(async || {
        create!(Establishment::factory() {
            organization: organization,
        })
        .await
    })
    .await
}

pub async fn staff(establishment: &Establishment, role: Role) -> laravel::Result<User> {
    as_owner(async || User::factory().working_at(establishment, role).create().await).await
}

pub async fn super_admin() -> laravel::Result<User> {
    as_owner(async || User::factory().super_admin().create().await).await
}

pub async fn plan() -> laravel::Result<Plan> {
    as_owner(async || Plan::factory().create().await).await
}
