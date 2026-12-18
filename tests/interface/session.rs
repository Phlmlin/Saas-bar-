use app::models::{Role, User};
use app::testing::as_owner;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant};

#[laravel::test]
async fn guests_get_the_login_page(app: Application) {
    app.get("/login").await.assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn protected_pages_send_guests_to_the_login_page(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_signed_in_user_skips_the_login_page(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    app.get("/login").acting_as(&a.owner).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn staff_sign_in_with_their_email_and_password(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.post("/login")
        .form([
            ("email", cashier.email.to_uppercase().as_str()),
            ("password", "password"),
        ])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&cashier);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_refused_in_french(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    app.post("/login")
        .form([("email", a.owner.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid_messages(&[("email", "Adresse e-mail ou mot de passe incorrect.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_disabled_account_cannot_sign_in(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let former = as_owner(async || {
        create!(User::factory().working_at(&a.establishment, Role::Server) {
            is_active: false,
        })
        .await
    })
    .await?;

    app.post("/login")
        .form([("email", former.email.as_str()), ("password", "password")])
        .await
        .assert_invalid_messages(&[("email", "Ce compte est désactivé. Contactez votre responsable.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failures_lock_the_login_for_a_while(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", a.owner.email.as_str()), ("password", "wrong")])
            .await
            .assert_invalid(&["email"]);
    }

    let response = app
        .post("/login")
        .json(json!({ "email": a.owner.email, "password": "password" }))
        .await;
    response.assert_status(422).assert_guest();
    assert!(response.text().contains("Trop de tentatives"));

    Ok(())
}

#[laravel::test]
async fn logging_out_returns_to_the_login_page_with_a_notice(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    app.delete("/session")
        .acting_as(&a.owner)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Vous êtes déconnecté.")
        .assert_guest();

    Ok(())
}
