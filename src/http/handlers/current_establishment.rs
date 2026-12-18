use laravel::prelude::*;

use crate::models::{Establishment, User};

/// Session key holding the site an owner is looking at; absent means all of their sites.
pub const SESSION_KEY: &str = "current_establishment_id";

#[laravel::input]
#[validate(authenticated)]
pub struct SelectEstablishment {
    pub establishment_id: Option<i64>,
}

/// Staff stay on their own site, so only an owner switches between sites.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<SelectEstablishment>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(user.is_owner(), 403)?;

    match input.establishment_id {
        Some(establishment_id) => {
            let establishment = Establishment::find(establishment_id).await?;
            laravel::abort_unless(
                establishment.is_some_and(|establishment| establishment.is_visible_to(&user)),
                404,
            )?;
            session.put(SESSION_KEY, establishment_id);
        }
        None => {
            session.forget(SESSION_KEY);
        }
    }

    Ok(Redirect::back())
}
