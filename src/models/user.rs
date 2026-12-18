use laravel::auth::{Access, Authenticatable, RememberToken, UserProvider, policy};
use laravel::container::singleton;
use laravel::db;
use laravel::db::Condition;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Establishment, Organization};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    SuperAdmin,
    Owner,
    Manager,
    Cashier,
    Server,
    Bar,
    Kitchen,
}

impl Role {
    /// Roles attached to a single establishment.
    pub const LOCAL: [Role; 5] = [Role::Manager, Role::Cashier, Role::Server, Role::Bar, Role::Kitchen];

    /// Local roles below the manager, who work the floor, the bar and the kitchen.
    pub const FIELD: [Role; 4] = [Role::Cashier, Role::Server, Role::Bar, Role::Kitchen];

    pub fn is_local(self) -> bool {
        Self::LOCAL.contains(&self)
    }

    pub fn is_field(self) -> bool {
        Self::FIELD.contains(&self)
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub organization_id: Option<i64>,
    pub establishment_id: Option<i64>,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    #[serde(skip)]
    #[auth(password)]
    pub password_hash: PasswordHash,
    /// Always `None` on the logged-in user: [`TenantUsers`] doesn't load it. Read it fresh to check
    /// a PIN.
    #[serde(skip)]
    pub pin_hash: Option<PasswordHash>,
    pub role: Role,
    #[default]
    pub is_active: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Option<Organization>>,
    #[belongs_to]
    pub establishment: BelongsTo<Option<Establishment>>,
}

impl User {
    pub fn is_super_admin(&self) -> bool {
        self.role == Role::SuperAdmin
    }

    pub fn is_owner(&self) -> bool {
        self.role == Role::Owner
    }

    pub fn manages(&self, establishment_id: i64) -> bool {
        self.role == Role::Manager && self.establishment_id == Some(establishment_id)
    }

    /// The accounts a user may see: the whole organization for an owner, the establishment's
    /// staff for a manager, and only themselves for everyone else.
    pub fn visible_to(user: &User) -> Condition {
        match (user.organization_id, user.establishment_id, user.role) {
            (Some(organization_id), _, Role::Owner) => User::organization_id.eq(organization_id),
            (Some(organization_id), Some(establishment_id), Role::Manager) => {
                User::organization_id.eq(organization_id) & User::establishment_id.eq(establishment_id)
            }
            (Some(_), _, _) => User::id.eq(user.id),
            // Keys are positive, so a user outside any organization sees no row.
            (None, _, _) => User::id.lt(0),
        }
    }

    fn shares_tenant_with(&self, other: &User) -> bool {
        self.organization_id.is_some()
            && self.organization_id == other.organization_id
            && (self.is_owner() || self.id == other.id || self.establishment_id == other.establishment_id)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        matches!(user.role, Role::Owner | Role::Manager)
    }

    pub fn create(user: &User) -> bool {
        matches!(user.role, Role::Owner | Role::Manager)
    }

    pub fn view(user: &User, member: &User) -> Access {
        if !user.shares_tenant_with(member) {
            Access::deny_as_not_found()
        } else if user.is_owner() || user.id == member.id || user.role == Role::Manager {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas consulter ce compte.")
        }
    }

    pub fn update(user: &User, member: &User) -> Access {
        if !user.shares_tenant_with(member) {
            Access::deny_as_not_found()
        } else if member.role.is_local()
            && (user.is_owner() || (user.role == Role::Manager && member.role != Role::Manager))
        {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas modifier ce compte.")
        }
    }

    /// Owners and managers set their own PIN, which approves sensitive operations. Below them, a
    /// PIN is set by the owner, or by the manager of the floor staff's own establishment.
    pub fn manage_pin(user: &User, member: &User) -> Access {
        let own = user.id == member.id && matches!(user.role, Role::Owner | Role::Manager);
        let as_owner = user.is_owner() && member.role.is_local();
        let as_manager = user.role == Role::Manager
            && member.role.is_field()
            && user.establishment_id.is_some()
            && user.establishment_id == member.establishment_id;

        if !user.shares_tenant_with(member) {
            Access::deny_as_not_found()
        } else if own || as_owner || as_manager {
            Access::allow()
        } else {
            Access::deny("Vous ne pouvez pas gérer le code PIN de ce compte.")
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            organization: Organization::factory(),
            name: fake.name(),
            email: fake.unique().email(),
            password_hash: "password",
            role: Role::Owner,
        })
    }

    pub fn super_admin(self) -> Self {
        self.state(|user, _| user.organization_id(None::<i64>).role(Role::SuperAdmin))
    }

    /// A staff member with `role` working at `establishment`.
    pub fn working_at(self, establishment: &Establishment, role: Role) -> Self {
        let (organization_id, establishment_id) = (establishment.organization_id, establishment.id);
        self.state(move |user, _| {
            user.organization_id(organization_id)
                .establishment_id(establishment_id)
                .role(role)
        })
    }

    pub fn owner_of(self, organization: &Organization) -> Self {
        let organization_id = organization.id;
        self.state(move |user, _| user.organization_id(organization_id).role(Role::Owner))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }
}

/// Finds users through `SECURITY DEFINER` functions: the session guard runs before the request's
/// tenant context exists, so row level security would hide every account from it.
#[singleton]
pub struct TenantUsers;

impl UserProvider for TenantUsers {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        db::query!("SELECT * FROM auth_user_by_id({id})").select_one_as().await
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<User>> {
        db::query!("SELECT * FROM auth_user_for_login({email})")
            .select_one_as()
            .await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let id = user.id;
        db::query!("UPDATE users SET password_hash = {password} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let id = user.id;
        db::query!("SELECT auth_set_remember_token({id}, {token})")
            .statement()
            .await?;
        Ok(())
    }
}
