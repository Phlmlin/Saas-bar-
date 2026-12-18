use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::home;
use crate::models::User;

const LOGIN_ATTEMPTS: Limit = Limit::per_minute(5);

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("Saisissez votre adresse e-mail."),
        email.message("Saisissez une adresse e-mail valide.")
    )]
    email: String,
    #[validate(required.message("Saisissez votre mot de passe."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", ())
}

/// Only failed attempts count against the limit, per e-mail and IP, so a cashier who mistypes
/// once on a shared till isn't locked out by the colleagues who signed in before.
pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, LOGIN_ATTEMPTS).await? {
        let seconds = throttled.retry_after().as_secs().max(1);
        invalid!(email => format!("Trop de tentatives. Réessayez dans {seconds} secondes."));
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, LOGIN_ATTEMPTS).await?;
        invalid!(email => "Adresse e-mail ou mot de passe incorrect.");
    };

    if !user.is_active {
        invalid!(email => "Ce compte est désactivé. Contactez votre responsable.");
    }

    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(home::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create).with("status", "Vous êtes déconnecté."))
}
