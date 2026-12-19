use laravel::prelude::*;

use crate::models::{Establishment, User};

/// Session key holding the site an owner is looking at; absent means all of their sites.
pub const SESSION_KEY: &str = "current_establishment_id";

#[laravel::input]
#[validate(authenticated)]
pub struct SelectEstablishment {
    pub establishment_id: Option<i64>,
}

/// The site an owner or a manager is working on: the one the owner picked, or the manager's own.
/// `None` when an owner is still looking at all of their sites.
pub async fn selected(user: &User, session: &Session) -> laravel::Result<Option<Establishment>> {
    let selected = if user.is_owner() {
        session.get::<i64>(SESSION_KEY)
    } else {
        user.establishment_id
    };

    Ok(match selected {
        Some(id) => Establishment::find(id).await?.filter(|site| site.is_visible_to(user)),
        None => None,
    })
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
