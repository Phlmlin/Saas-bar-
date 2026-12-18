use laravel::prelude::*;

use crate::actions::subscriptions::{self, ActivateSubscription};
use crate::models::{Organization, User};

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    mut organization: Organization,
    Valid(input): Valid<ActivateSubscription>,
) -> laravel::Result<Redirect> {
    subscriptions::activate(&admin, &mut organization, input).await?;

    Ok(Redirect::back())
}
