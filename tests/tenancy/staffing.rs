use app::models::{Role, User};
use app::testing::as_owner;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};

fn new_member(role: &str, establishment_id: i64) -> serde_json::Value {
    json!({
        "name": "Awa Nzé",
        "email": "Awa.Nze@Example.com",
        "phone": "+241 77 00 00 00",
        "password": "motdepasse-solide",
        "role": role,
        "establishment_id": establishment_id,
    })
}

async fn find_by_email(email: &str) -> laravel::Result<Option<User>> {
    let email = email.to_owned();
    as_owner(async || User::query().filter(User::email.eq(email)).first().await).await
}

#[laravel::test]
async fn an_owner_hires_staff_for_any_of_their_sites(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let second = establishment_of(&a.organization).await?;

    app.post("/users")
        .acting_as(&a.owner)
        .json(new_member("manager", second.id))
        .await
        .assert_redirect();

    let member = find_by_email("awa.nze@example.com").await?.expect("a new account");
    assert_eq!(member.role, Role::Manager);
    assert_eq!(member.organization_id, Some(a.organization.id));
    assert_eq!(member.establishment_id, Some(second.id));
    assert!(member.pin_hash.is_none());

    Ok(())
}

#[laravel::test]
async fn a_manager_hires_only_floor_staff_for_their_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.post("/users")
        .acting_as(&manager)
        .json(new_member("manager", a.establishment.id))
        .await
        .assert_forbidden();
    app.post("/users")
        .acting_as(&manager)
        .json(new_member("cashier", sister_site.id))
        .await
        .assert_forbidden();
    assert!(find_by_email("awa.nze@example.com").await?.is_none());

    app.post("/users")
        .acting_as(&manager)
        .json(new_member("kitchen", a.establishment.id))
        .await
        .assert_redirect();
    let member = find_by_email("awa.nze@example.com").await?.expect("a new account");
    assert_eq!(member.role, Role::Kitchen);

    Ok(())
}

#[laravel::test]
async fn nobody_creates_owners_or_super_admins_here(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;

    for role in ["owner", "super_admin", "controller"] {
        app.post("/users")
            .acting_as(&a.owner)
            .json(new_member(role, a.establishment.id))
            .await
            .assert_unprocessable()
            .assert_invalid(&["role"]);
    }

    Ok(())
}

#[laravel::test]
async fn floor_staff_cannot_hire(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.post("/users")
        .acting_as(&cashier)
        .json(new_member("server", a.establishment.id))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn staff_never_lands_in_another_tenants_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;

    app.post("/users")
        .acting_as(&a.owner)
        .json(new_member("cashier", b.establishment.id))
        .await
        .assert_not_found();
    assert!(find_by_email("awa.nze@example.com").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn an_email_taken_in_another_tenant_is_reported(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let mut input = new_member("cashier", a.establishment.id);
    input["email"] = json!(b.owner.email.to_uppercase());

    app.post("/users")
        .acting_as(&a.owner)
        .json(input)
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    Ok(())
}
