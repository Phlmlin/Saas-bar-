use app::actions::pin;
use app::models::{Role, User};
use app::testing::as_owner;
use laravel::db;
use laravel::model::update;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};

fn pin_input(pin: &str) -> serde_json::Value {
    json!({ "pin": pin, "pin_confirmation": pin })
}

async fn stored_pin_hash(user: &User) -> laravel::Result<Option<String>> {
    let id = user.id;
    as_owner(async || {
        db::query!("SELECT pin_hash FROM users WHERE id = {id}")
            .scalar::<Option<String>>()
            .await
    })
    .await
    .map(Option::flatten)
}

#[laravel::test]
async fn a_pin_is_stored_hashed_and_never_shown(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.put(format!("/users/{}/pin", cashier.id))
        .acting_as(&a.owner)
        .json(pin_input("482913"))
        .await
        .assert_redirect();

    let stored = stored_pin_hash(&cashier).await?.expect("a PIN hash");
    assert!(stored.starts_with('$'));
    assert!(!stored.contains("482913"));

    let page = app.get(format!("/users/{}", cashier.id)).acting_as(&a.owner).await;
    page.assert_inertia()
        .component("Users/Show")
        .equals("has_pin", true)
        .missing("user.pin_hash");
    assert!(!page.text().contains(&stored));

    Ok(())
}

#[laravel::test]
async fn a_pin_has_four_to_six_digits(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    for bad in ["123", "1234567", "12a4", "12 34", ""] {
        app.put(format!("/users/{}/pin", cashier.id))
            .acting_as(&a.owner)
            .json(pin_input(bad))
            .await
            .assert_unprocessable()
            .assert_invalid(&["pin"]);
    }
    app.put(format!("/users/{}/pin", cashier.id))
        .acting_as(&a.owner)
        .json(json!({ "pin": "1234", "pin_confirmation": "4321" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["pin"]);

    assert_eq!(stored_pin_hash(&cashier).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_manager_only_manages_pins_of_their_floor_staff(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let other_manager = staff(&a.establishment, Role::Manager).await?;
    let server = staff(&a.establishment, Role::Server).await?;
    let sister_cashier = staff(&sister_site, Role::Cashier).await?;

    app.put(format!("/users/{}/pin", server.id))
        .acting_as(&manager)
        .json(pin_input("2580"))
        .await
        .assert_redirect();
    app.put(format!("/users/{}/pin", manager.id))
        .acting_as(&manager)
        .json(pin_input("1357"))
        .await
        .assert_redirect();

    app.put(format!("/users/{}/pin", other_manager.id))
        .acting_as(&manager)
        .json(pin_input("0000"))
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}/pin", other_manager.id))
        .acting_as(&manager)
        .json(json!({}))
        .await
        .assert_forbidden();
    for outsider in [&a.owner, &sister_cashier] {
        app.put(format!("/users/{}/pin", outsider.id))
            .acting_as(&manager)
            .json(pin_input("0000"))
            .await
            .assert_not_found();
    }

    assert_eq!(stored_pin_hash(&other_manager).await?, None);
    assert_eq!(stored_pin_hash(&a.owner).await?, None);
    assert_eq!(stored_pin_hash(&sister_cashier).await?, None);

    Ok(())
}

#[laravel::test]
async fn floor_staff_cannot_set_pins(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let server = staff(&a.establishment, Role::Server).await?;

    app.put(format!("/users/{}/pin", cashier.id))
        .acting_as(&cashier)
        .json(pin_input("1111"))
        .await
        .assert_forbidden();
    app.put(format!("/users/{}/pin", server.id))
        .acting_as(&cashier)
        .json(pin_input("1111"))
        .await
        .assert_forbidden();
    assert_eq!(stored_pin_hash(&server).await?, None);

    Ok(())
}

#[laravel::test]
async fn an_owner_resets_and_removes_a_pin(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let b_cashier = staff(&b.establishment, Role::Cashier).await?;

    app.put(format!("/users/{}/pin", manager.id))
        .acting_as(&a.owner)
        .json(pin_input("9876"))
        .await
        .assert_redirect();
    let first = stored_pin_hash(&manager).await?;
    app.put(format!("/users/{}/pin", manager.id))
        .acting_as(&a.owner)
        .json(pin_input("6789"))
        .await
        .assert_redirect();
    assert_ne!(stored_pin_hash(&manager).await?, first);

    app.delete(format!("/users/{}/pin", manager.id))
        .acting_as(&a.owner)
        .json(json!({}))
        .await
        .assert_redirect();
    assert_eq!(stored_pin_hash(&manager).await?, None);

    app.put(format!("/users/{}/pin", b_cashier.id))
        .acting_as(&a.owner)
        .json(pin_input("1234"))
        .await
        .assert_not_found();
    assert_eq!(stored_pin_hash(&b_cashier).await?, None);

    Ok(())
}

#[laravel::test]
async fn verify_reads_the_pin_from_the_database(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    app.put(format!("/users/{}/pin", manager.id))
        .acting_as(&a.owner)
        .json(pin_input("4826"))
        .await
        .assert_redirect();

    // The user object in hand is stale: it never had a PIN. Only the database knows it.
    assert!(manager.pin_hash.is_none());
    app::actions::tenancy::set_context(Some(&a.owner)).await?;
    assert!(pin::verify(manager.id, "4826").await?);
    assert!(!pin::verify(manager.id, "4827").await?);

    Ok(())
}

#[laravel::test]
async fn verify_refuses_inactive_accounts_and_accounts_without_a_pin(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let without_pin = staff(&a.establishment, Role::Manager).await?;
    app.put(format!("/users/{}/pin", manager.id))
        .acting_as(&a.owner)
        .json(pin_input("4826"))
        .await
        .assert_redirect();

    app::actions::tenancy::set_context(Some(&a.owner)).await?;
    assert!(!pin::verify(without_pin.id, "").await?);
    assert!(!pin::verify(without_pin.id, "4826").await?);

    as_owner(async || {
        let mut manager = User::find_or_fail(manager.id).await?;
        update!(manager { is_active: false }).await
    })
    .await?;
    assert!(!pin::verify(manager.id, "4826").await?);

    Ok(())
}

#[laravel::test]
async fn verify_cannot_reach_another_tenants_account(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let b_manager = staff(&b.establishment, Role::Manager).await?;
    app.put(format!("/users/{}/pin", b_manager.id))
        .acting_as(&b.owner)
        .json(pin_input("4826"))
        .await
        .assert_redirect();

    app::actions::tenancy::set_context(Some(&a.owner)).await?;
    assert!(!pin::verify(b_manager.id, "4826").await?);

    Ok(())
}
