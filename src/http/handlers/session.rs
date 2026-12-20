use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::home;
use crate::models::{Role, User};

const INTENDED_SESSION_KEY: &str = "url.intended";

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
pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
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

    let origin = login.request().origin();
    if let Some(intended) = session.get::<String>(INTENDED_SESSION_KEY)
        && !can_land_on(&user, &intended, &origin)
    {
        session.forget(INTENDED_SESSION_KEY);
    }

    Ok(Redirect::intended(home::show, ()))
}

fn can_land_on(user: &User, intended: &str, origin: &str) -> bool {
    let Some(path) = normalize_internal_path(intended, origin) else {
        return false;
    };

    let is_admin_path = path == "/admin" || path.starts_with("/admin/");
    if user.is_super_admin() {
        return path == "/" || is_admin_path;
    }
    if is_admin_path {
        return false;
    }

    match user.role {
        Role::SuperAdmin => path == "/" || is_admin_path,
        Role::Owner => {
            !starts_with_segment(path, "/terrain")
                && !starts_with_segment(path, "/pos")
                && !starts_with_segment(path, "/preparation")
        }
        Role::Manager => {
            !starts_with_segment(path, "/organization")
                && !starts_with_segment(path, "/subscription")
                && path.trim_end_matches('/') != "/establishments"
        }
        Role::Cashier => {
            starts_with_segment(path, "/terrain")
                || starts_with_segment(path, "/pos")
                || starts_with_segment(path, "/customer-tabs")
                || is_site_customer_tabs(path)
                || is_shift_detail_or_closure(path)
        }
        Role::Server => {
            starts_with_segment(path, "/terrain")
                || starts_with_segment(path, "/pos")
                || starts_with_segment(path, "/customer-tabs")
                || is_site_customer_tabs(path)
        }
        Role::Bar | Role::Kitchen => starts_with_segment(path, "/preparation") || starts_with_segment(path, "/terrain"),
    }
}

fn normalize_internal_path<'a>(raw: &'a str, origin: &str) -> Option<&'a str> {
    let relative = if let Some(rest) = raw.strip_prefix(origin) {
        if rest.is_empty() {
            "/"
        } else if rest.starts_with('/') && !rest.starts_with("//") {
            rest
        } else {
            return None;
        }
    } else if raw.starts_with('/') && !raw.starts_with("//") {
        raw
    } else {
        return None;
    };

    Some(relative.split(['?', '#']).next().unwrap_or(relative))
}

fn starts_with_segment(path: &str, prefix: &str) -> bool {
    path == prefix || path.starts_with(&format!("{prefix}/"))
}

fn is_positive_id(segment: &str) -> bool {
    !segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit())
}

fn is_site_customer_tabs(path: &str) -> bool {
    let mut parts = path.trim_start_matches('/').split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("establishments"), Some(id), Some("customer-tabs"), None) if is_positive_id(id)
    )
}

fn is_shift_detail_or_closure(path: &str) -> bool {
    let mut parts = path.trim_start_matches('/').split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("shifts"), Some(id), None, None, None)
            | (Some("shifts"), Some(id), Some("closure"), Some("create"), None)
            if is_positive_id(id)
    )
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create).with("status", "Vous êtes déconnecté."))
}
