use laravel::db;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::audit;
use crate::models::{Organization, OrganizationStatus, Plan, Role, User};

fn default_true() -> bool {
    true
}

/// Super admin routes are guarded by `ensure_super_admin`, so any signed-in caller here is one.
#[laravel::input]
#[validate(authenticated)]
pub struct CreateOrganization {
    #[validate(
        required.message("Saisissez le nom de l'organisation."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[validate(
        required.message("Saisissez le nom du propriétaire."),
        max_length(255).message("Le nom du propriétaire ne peut pas dépasser 255 caractères.")
    )]
    pub owner_name: String,
    #[validate(max_length(50).message("Le téléphone ne peut pas dépasser 50 caractères."))]
    pub phone: Option<String>,
    #[transform(lowercase)]
    #[validate(
        email.message("Saisissez une adresse e-mail d'organisation valide."),
        max_length(255).message("L'adresse e-mail ne peut pas dépasser 255 caractères.")
    )]
    pub email: Option<String>,
    #[transform(lowercase)]
    #[validate(
        required.message("Saisissez l'adresse e-mail de connexion du propriétaire."),
        email.message("Saisissez une adresse e-mail valide."),
        max_length(255).message("L'adresse e-mail ne peut pas dépasser 255 caractères.")
    )]
    pub owner_email: String,
    #[validate(
        required.message("Saisissez un mot de passe initial."),
        min_length(8).message("Le mot de passe compte au moins 8 caractères.")
    )]
    pub owner_password: Password,
    #[validate(
        required.message("Indiquez le nombre maximal d'établissements."),
        min_value(1).message("Le quota d'établissements doit être d'au moins 1."),
        max_value(1000).message("Le quota d'établissements ne peut pas dépasser 1 000."),
        invalid = "Le nombre d'établissements est un nombre entier."
    )]
    pub max_establishments: i32,
    #[serde(default = "default_initial_status")]
    #[validate(
        one_of([OrganizationStatus::Trial, OrganizationStatus::Active])
            .message("Le statut initial doit être Essai ou Actif.")
    )]
    pub status: OrganizationStatus,
}

fn default_initial_status() -> OrganizationStatus {
    OrganizationStatus::Trial
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangeOrganizationStatus {
    #[validate(
        required.message("Choisissez un statut."),
        invalid = "Choisissez un statut valide."
    )]
    pub status: OrganizationStatus,
    #[validate(max_length(500).message("Le motif ne peut pas dépasser 500 caractères."))]
    pub reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SavePlan {
    #[validate(
        required.message("Saisissez le nom du forfait."),
        max_length(255).message("Le nom ne peut pas dépasser 255 caractères.")
    )]
    pub name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("Saisissez l'identifiant du forfait."),
        max_length(100).message("L'identifiant ne peut pas dépasser 100 caractères.")
    )]
    pub slug: String,
    #[validate(
        required.message("Saisissez le tarif mensuel."),
        min_value(0).message("Le tarif mensuel ne peut pas être négatif."),
        invalid = "Le tarif mensuel est un nombre entier de FCFA."
    )]
    pub price_monthly_xaf: i64,
    #[validate(
        required.message("Saisissez le tarif annuel."),
        min_value(0).message("Le tarif annuel ne peut pas être négatif."),
        invalid = "Le tarif annuel est un nombre entier de FCFA."
    )]
    pub price_yearly_xaf: i64,
    #[validate(
        required.message("Indiquez le nombre maximal d'établissements."),
        min_value(1).message("Le quota d'établissements doit être d'au moins 1."),
        max_value(1000).message("Le quota d'établissements ne peut pas dépasser 1 000."),
        invalid = "Le nombre d'établissements est un nombre entier."
    )]
    pub max_establishments: i32,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

/// Creates a client organization together with its owner account in one transaction.
pub async fn create_organization(admin: &User, input: CreateOrganization) -> laravel::Result<Organization> {
    let created = db::transaction(async |_| {
        let organization = create!(Organization {
            name: &input.name,
            owner_name: &input.owner_name,
            phone: input.phone.as_deref(),
            email: input.email.as_deref(),
            status: input.status,
            max_establishments: input.max_establishments,
        })
        .await?;

        let owner = create!(User {
            organization_id: organization.id,
            name: &input.owner_name,
            email: &input.owner_email,
            phone: input.phone.as_deref(),
            password_hash: &input.owner_password,
            role: Role::Owner,
            is_active: true,
        })
        .await?;

        audit::record_platform_action(
            admin,
            Some(organization.id),
            "organization.created",
            json!({
                "name": organization.name,
                "owner_id": owner.id,
                "owner_email": owner.email,
                "status": organization.status,
                "max_establishments": organization.max_establishments,
            }),
        )
        .await?;

        Ok(organization)
    })
    .await;

    match created {
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(owner_email => "Cette adresse e-mail est déjà utilisée par un autre compte.")
        }
        result => result,
    }
}

pub async fn change_status(
    admin: &User,
    organization: &mut Organization,
    input: ChangeOrganizationStatus,
) -> laravel::Result<()> {
    let before = organization.status;
    let reason = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);

    if before == input.status && reason.is_none() {
        return Ok(());
    }

    db::transaction(async |_| {
        update!(organization { status: input.status }).await?;

        audit::record_platform_action(
            admin,
            Some(organization.id),
            "organization.status_changed",
            json!({
                "before": before,
                "after": input.status,
                "reason": reason,
            }),
        )
        .await?;

        Ok(())
    })
    .await
}

pub async fn create_plan(admin: &User, input: SavePlan) -> laravel::Result<Plan> {
    let slug = validated_slug(&input.slug)?;

    let created = db::transaction(async |_| {
        let plan = create!(Plan {
            name: &input.name,
            slug: slug.as_str(),
            price_monthly_xaf: input.price_monthly_xaf,
            price_yearly_xaf: input.price_yearly_xaf,
            max_establishments: input.max_establishments,
            is_active: input.is_active,
        })
        .await?;

        audit::record_platform_action(
            admin,
            None,
            "plan.created",
            json!({
                "plan_id": plan.id,
                "name": plan.name,
                "slug": plan.slug,
                "price_monthly_xaf": plan.price_monthly_xaf,
                "price_yearly_xaf": plan.price_yearly_xaf,
                "max_establishments": plan.max_establishments,
                "is_active": plan.is_active,
            }),
        )
        .await?;

        Ok(plan)
    })
    .await;

    match created {
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(slug => "Cet identifiant de forfait est déjà utilisé.")
        }
        result => result,
    }
}

pub async fn update_plan(admin: &User, plan: &mut Plan, input: SavePlan) -> laravel::Result<()> {
    let slug = validated_slug(&input.slug)?;
    let before = json!({
        "name": plan.name,
        "slug": plan.slug,
        "price_monthly_xaf": plan.price_monthly_xaf,
        "price_yearly_xaf": plan.price_yearly_xaf,
        "max_establishments": plan.max_establishments,
        "is_active": plan.is_active,
    });

    let updated = db::transaction(async |_| {
        update!(plan {
            name: &input.name,
            slug: slug.as_str(),
            price_monthly_xaf: input.price_monthly_xaf,
            price_yearly_xaf: input.price_yearly_xaf,
            max_establishments: input.max_establishments,
            is_active: input.is_active,
        })
        .await?;

        audit::record_platform_action(
            admin,
            None,
            "plan.updated",
            json!({
                "plan_id": plan.id,
                "before": before,
                "after": {
                    "name": plan.name,
                    "slug": plan.slug,
                    "price_monthly_xaf": plan.price_monthly_xaf,
                    "price_yearly_xaf": plan.price_yearly_xaf,
                    "max_establishments": plan.max_establishments,
                    "is_active": plan.is_active,
                },
            }),
        )
        .await?;

        Ok(())
    })
    .await;

    match updated {
        Err(error) if db::is_unique_violation(&error) => {
            invalid!(slug => "Cet identifiant de forfait est déjà utilisé.")
        }
        result => result,
    }
}

fn validated_slug(raw: &str) -> laravel::Result<String> {
    let slug = raw.trim().to_lowercase();
    let valid = !slug.is_empty()
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && !slug.contains("--")
        && slug
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');

    if !valid {
        invalid!(slug => "Utilisez uniquement des lettres minuscules sans accent, des chiffres et des tirets.");
    }

    Ok(slug)
}
