use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::actions::establishments;
use crate::models::organization::gabon_phone;
use crate::models::{Organization, User};

#[model]
pub struct Establishment {
    pub id: i64,
    pub organization_id: i64,
    pub name: String,
    pub city: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    #[default]
    pub currency: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
}

impl Establishment {
    /// The establishments a user may see: all of an owner's sites, or only the staff member's own.
    pub fn visible_to(user: &User) -> Condition {
        match (user.organization_id, user.establishment_id) {
            (Some(organization_id), _) if user.is_owner() => Establishment::organization_id.eq(organization_id),
            (Some(organization_id), Some(establishment_id)) => {
                Establishment::organization_id.eq(organization_id) & Establishment::id.eq(establishment_id)
            }
            // Keys are positive, so a user outside any organization sees no row.
            _ => Establishment::id.lt(0),
        }
    }

    pub fn is_visible_to(&self, user: &User) -> bool {
        user.organization_id == Some(self.organization_id)
            && (user.is_owner() || user.establishment_id == Some(self.id))
    }

    /// The owner runs every site; a manager runs their own.
    pub fn is_managed_by(&self, user: &User) -> bool {
        self.is_visible_to(user) && (user.is_owner() || user.manages(self.id))
    }
}

pub struct EstablishmentPolicy;

#[policy]
impl EstablishmentPolicy {
    pub fn view(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if user.is_owner() || user.manages(establishment.id) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas consulter cet établissement.")
        }
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        let Some(organization_id) = user.organization_id.filter(|_| user.is_owner()) else {
            return Ok(Access::deny("Seul le propriétaire peut ouvrir un établissement."));
        };

        let organization = Organization::find_or_fail(organization_id).await?;
        if !establishments::has_room(&organization).await? {
            return Ok(Access::deny(
                "Votre forfait ne permet pas d'ouvrir un établissement supplémentaire.",
            ));
        }

        Ok(Access::allow())
    }

    pub fn update(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas modifier cet établissement.")
        }
    }
}

#[factory(Establishment)]
pub struct EstablishmentFactory;

impl EstablishmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Establishment> {
        create!(Establishment {
            organization: Organization::factory(),
            name: fake.company(),
            city: fake.city(),
            address: fake.street_address(),
            phone: gabon_phone(fake),
        })
    }
}
