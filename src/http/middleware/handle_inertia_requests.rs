use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::current_establishment;
use crate::models::{Establishment, Organization, OrganizationStatus, Subscription, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session = request.session().ok();
        let user: Option<User> = request.user().await?;

        // A disabled account gets no tenant context in the database either.
        let tenant = match &user {
            Some(user) if user.is_active => {
                tenant(
                    user,
                    session.and_then(|session| session.get(current_establishment::SESSION_KEY)),
                )
                .await?
            }
            _ => Value::Null,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => session.and_then(|session| session.get::<String>("status")),
            auth => json!({
                "user": user.as_ref().map(|user| json!({
                    "id": user.id,
                    "name": user.name,
                    "email": user.email,
                    "role": user.role,
                })),
            }),
            tenant,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

/// What every page of a tenant needs for its navigation: the organization and its subscription
/// state, the sites the user may see, and the one they are looking at.
async fn tenant(user: &User, selected: Option<i64>) -> laravel::Result<Value> {
    let Some(organization_id) = user.organization_id else {
        return Ok(Value::Null);
    };
    let organization = Organization::find_or_fail(organization_id).await?;
    let establishments = Establishment::query()
        .filter(Establishment::visible_to(user))
        .order_by(Establishment::name.asc())
        .order_by(Establishment::id.asc())
        .get()
        .await?;

    let current = if user.is_owner() {
        selected
    } else {
        user.establishment_id
    }
    .filter(|id| establishments.iter().any(|establishment| establishment.id == *id));

    Ok(json!({
        "organization": {
            "id": organization.id,
            "name": organization.name,
            "status": organization.status,
            "grace_days_left": grace_days_left(&organization).await?,
        },
        "establishments": establishments
            .iter()
            .map(|establishment| json!({
                "id": establishment.id,
                "name": establishment.name,
                "city": establishment.city,
            }))
            .collect::<Vec<_>>(),
        "current_establishment_id": current,
    }))
}

async fn grace_days_left(organization: &Organization) -> laravel::Result<Option<i64>> {
    if organization.status != OrganizationStatus::GracePeriod {
        return Ok(None);
    }

    let subscription = Subscription::query()
        .filter(Subscription::organization_id.eq(organization.id))
        .order_by(Subscription::ends_at.desc())
        .first()
        .await?;

    Ok(subscription.map(|subscription| {
        let seconds = subscription
            .grace_ends_at
            .duration_since(laravel::now().timestamp())
            .as_secs();
        (seconds + 86_399).div_euclid(86_400).max(0)
    }))
}
