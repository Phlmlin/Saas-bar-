use laravel::model::create;

use crate::models::{Establishment, EstablishmentPolicy, Organization};

#[laravel::input(fills = Establishment)]
#[validate(authorize(EstablishmentPolicy::create))]
pub struct OpenEstablishment {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub city: Option<String>,
    #[validate(max_length(255))]
    pub address: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
}

/// Opens a site within the organization's plan limit. Deactivated sites still count, so closing
/// and reopening one never gets around the plan.
pub async fn open(organization_id: i64, input: OpenEstablishment) -> laravel::Result<Establishment> {
    // Serializes openings for one organization: a concurrent request waits here, then counts the
    // site the first one added.
    let organization = Organization::query()
        .filter(Organization::id.eq(organization_id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if !has_room(&organization).await? {
        laravel::abort!(
            403,
            "Votre forfait ne permet pas d'ouvrir un établissement supplémentaire."
        );
    }

    create!(Establishment {
        organization_id,
        ..input
    })
    .await
}

pub async fn has_room(organization: &Organization) -> laravel::Result<bool> {
    Ok(count(organization.id).await? < u64::try_from(organization.max_establishments).unwrap_or_default())
}

pub async fn count(organization_id: i64) -> laravel::Result<u64> {
    Establishment::query()
        .filter(Establishment::organization_id.eq(organization_id))
        .count()
        .await
}
