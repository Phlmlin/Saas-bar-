use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Establishment, Organization, OrganizationStatus, Role, User};

/// Demo accounts for local development; every password is `password`.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory().super_admin() {
        name: "Super Admin",
        email: "admin@example.com",
    })
    .await?;

    let organization = create!(Organization::factory().status(OrganizationStatus::Active).max_establishments(3) {
        name: "Groupe Démo",
        owner_name: "Awa Démo",
    })
    .await?;
    let maquis = create!(Establishment::factory() {
        organization: &organization,
        name: "Le Maquis",
        city: "Libreville",
    })
    .await?;
    create!(Establishment::factory() {
        organization: &organization,
        name: "Bar de la Plage",
        city: "Port-Gentil",
    })
    .await?;

    create!(User::factory().owner_of(&organization) {
        name: "Awa Démo",
        email: "owner@example.com",
    })
    .await?;
    create!(User::factory().working_at(&maquis, Role::Manager) {
        name: "Paul Gérant",
        email: "manager@example.com",
    })
    .await?;
    create!(User::factory().working_at(&maquis, Role::Cashier) {
        name: "Inès Caisse",
        email: "cashier@example.com",
    })
    .await?;

    Ok(())
}
