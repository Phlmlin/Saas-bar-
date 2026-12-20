use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationStatus {
    Trial,
    Active,
    GracePeriod,
    ReadOnly,
    Suspended,
}

#[model]
pub struct Organization {
    pub id: i64,
    pub name: String,
    pub owner_name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    #[default]
    pub status: OrganizationStatus,
    #[default]
    pub max_establishments: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Organization {
    pub fn is_suspended(&self) -> bool {
        self.status == OrganizationStatus::Suspended
    }

    pub fn accepts_writes(&self) -> bool {
        !matches!(
            self.status,
            OrganizationStatus::ReadOnly | OrganizationStatus::Suspended
        )
    }
}

pub struct OrganizationPolicy;

#[policy]
impl OrganizationPolicy {
    pub fn view(user: &User, organization: &Organization) -> Access {
        if user.organization_id != Some(organization.id) {
            Access::deny_as_not_found()
        } else if user.is_owner() {
            Access::allow()
        } else {
            Access::deny("Seul le propriétaire peut consulter l'organisation.")
        }
    }

    pub fn update(user: &User, organization: &Organization) -> Access {
        if user.organization_id != Some(organization.id) {
            Access::deny_as_not_found()
        } else if user.is_owner() {
            Access::allow()
        } else {
            Access::deny("Seul le propriétaire peut modifier l'organisation.")
        }
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: fake.company(),
            owner_name: fake.name(),
            phone: gabon_phone(fake),
            email: fake.unique().email(),
            status: OrganizationStatus::Active,
        })
    }

    pub fn status(self, status: OrganizationStatus) -> Self {
        self.state(move |organization, _| organization.status(status))
    }

    pub fn max_establishments(self, max: i32) -> Self {
        self.state(move |organization, _| organization.max_establishments(max))
    }
}

pub(crate) fn gabon_phone(fake: &mut Faker) -> String {
    let prefix = if fake.number(0..=1) == 0 { "77" } else { "66" };
    format!(
        "+241 {prefix} {:02} {:02} {:02}",
        fake.number(10..=99),
        fake.number(10..=99),
        fake.number(10..=99)
    )
}
