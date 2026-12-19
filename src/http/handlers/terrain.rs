use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::shifts;
use crate::http::handlers::establishments::{self, tables};
use crate::models::{Establishment, Role, User};

/// The till card of the floor screen. It says whether the till is open, never what it holds.
#[derive(Serialize)]
struct Till {
    establishment_id: i64,
    open: Option<OpenTill>,
}

#[derive(Serialize)]
struct OpenTill {
    id: i64,
    opened_by: Option<String>,
    opened_at: Timestamp,
}

/// The floor space belongs to a site, so only staff attached to one may open it. Those who serve
/// guests get the floor plan, those who keep the till its state; the bar and the kitchen keep
/// their own screen.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    laravel::abort_unless(user.role.is_local(), 403)?;

    let establishment = match user.establishment_id {
        Some(establishment_id) => Some(Establishment::find_or_fail(establishment_id).await?),
        None => None,
    };
    let serves_guests = matches!(user.role, Role::Manager | Role::Cashier | Role::Server);
    let keeps_till = matches!(user.role, Role::Manager | Role::Cashier);

    let floor_plan = match &establishment {
        Some(establishment) if serves_guests => Some(tables::tables_of(establishment).await?),
        _ => None,
    };
    let till = match &establishment {
        Some(establishment) if keeps_till => Some(till_of(establishment).await?),
        _ => None,
    };

    Ok(inertia::render("Terrain/Home", props! { "tables" => floor_plan, till }))
}

async fn till_of(establishment: &Establishment) -> laravel::Result<Till> {
    let open = match shifts::open_shift_of(establishment.id).await? {
        Some(shift) => Some(OpenTill {
            id: shift.id,
            opened_by: establishments::shifts::names_of(vec![shift.user_id])
                .await?
                .remove(&shift.user_id),
            opened_at: shift.opened_at,
        }),
        None => None,
    };

    Ok(Till {
        establishment_id: establishment.id,
        open,
    })
}
