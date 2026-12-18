use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Establishment, User};

#[model]
pub struct Category {
    pub id: i64,
    pub organization_id: i64,
    pub establishment_id: i64,
    pub name: String,
    #[default]
    pub sort_order: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub establishment: BelongsTo<Establishment>,
}

impl Category {
    fn is_managed_by(&self, user: &User) -> bool {
        user.organization_id == Some(self.organization_id) && (user.is_owner() || user.manages(self.establishment_id))
    }
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn create(user: &User, establishment: &Establishment) -> Access {
        if !establishment.is_visible_to(user) {
            Access::deny_as_not_found()
        } else if establishment.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas modifier le catalogue de cet établissement.")
        }
    }

    pub fn update(user: &User, category: &Category) -> Access {
        if category.is_managed_by(user) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }

    pub fn delete(user: &User, category: &Category) -> Access {
        Self::update(user, category)
    }
}
