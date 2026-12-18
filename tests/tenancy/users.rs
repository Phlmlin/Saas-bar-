use app::models::{Role, User};
use app::testing::as_owner;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};

#[laravel::test]
async fn an_owner_lists_only_their_own_staff(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    staff(&a.establishment, Role::Cashier).await?;
    staff(&b.establishment, Role::Cashier).await?;

    app.get("/users")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Users/Index")
        .has_count("users", 2)
        .each("users", |user| {
            user.equals("organization_id", a.organization.id)
                .missing("password_hash")
                .missing("pin_hash")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_read_or_modify_another_tenants_staff(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let cashier_b = staff(&b.establishment, Role::Cashier).await?;

    app.get(format!("/users/{}", cashier_b.id))
        .acting_as(&a.owner)
        .await
        .assert_not_found();

    app.patch(format!("/users/{}", cashier_b.id))
        .acting_as(&a.owner)
        .json(json!({
            "name": "Piraté",
            "role": "manager",
            "establishment_id": a.establishment.id,
            "is_active": false,
        }))
        .await
        .assert_not_found();

    let untouched = as_owner(async || User::find_or_fail(cashier_b.id).await).await?;
    assert_eq!(untouched.name, cashier_b.name);
    assert_eq!(untouched.role, Role::Cashier);
    assert_eq!(untouched.organization_id, Some(b.organization.id));
    assert!(untouched.is_active);

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_move_staff_into_another_tenants_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.patch(format!("/users/{}", cashier.id))
        .acting_as(&a.owner)
        .json(json!({
            "name": cashier.name,
            "role": "cashier",
            "establishment_id": b.establishment.id,
            "is_active": true,
        }))
        .await
        .assert_not_found();

    let untouched = as_owner(async || User::find_or_fail(cashier.id).await).await?;
    assert_eq!(untouched.establishment_id, Some(a.establishment.id));

    Ok(())
}

#[laravel::test]
async fn an_owner_promotes_and_moves_their_staff(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let second_bar = establishment_of(&a.organization).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.patch(format!("/users/{}", cashier.id))
        .acting_as(&a.owner)
        .json(json!({
            "name": "Awa",
            "role": "manager",
            "establishment_id": second_bar.id,
            "is_active": true,
        }))
        .await
        .assert_redirect();

    let updated = as_owner(async || User::find_or_fail(cashier.id).await).await?;
    assert_eq!(updated.role, Role::Manager);
    assert_eq!(updated.establishment_id, Some(second_bar.id));

    Ok(())
}

#[laravel::test]
async fn a_manager_only_manages_field_staff_of_their_establishment(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let sister_bar = establishment_of(&a.organization).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let server = staff(&a.establishment, Role::Server).await?;
    let other_manager = staff(&a.establishment, Role::Manager).await?;
    let sister_cashier = staff(&sister_bar, Role::Cashier).await?;

    app.get("/users")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .has_count("users", 3);

    app.get(format!("/users/{}", sister_cashier.id))
        .acting_as(&manager)
        .await
        .assert_not_found();

    let edit = |role: &str| {
        json!({
            "name": "Nouveau nom",
            "role": role,
            "establishment_id": a.establishment.id,
            "is_active": true,
        })
    };

    app.patch(format!("/users/{}", server.id))
        .acting_as(&manager)
        .json(edit("bar"))
        .await
        .assert_redirect();
    assert_eq!(
        as_owner(async || User::find_or_fail(server.id).await).await?.role,
        Role::Bar
    );

    app.patch(format!("/users/{}", server.id))
        .acting_as(&manager)
        .json(edit("manager"))
        .await
        .assert_forbidden();

    app.patch(format!("/users/{}", other_manager.id))
        .acting_as(&manager)
        .json(edit("manager"))
        .await
        .assert_forbidden();

    app.patch(format!("/users/{}", a.owner.id))
        .acting_as(&manager)
        .json(edit("cashier"))
        .await
        .assert_not_found();
    assert_eq!(
        as_owner(async || User::find_or_fail(a.owner.id).await).await?.role,
        Role::Owner
    );

    Ok(())
}

#[laravel::test]
async fn field_staff_only_see_their_own_account(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let colleague = staff(&a.establishment, Role::Server).await?;

    app.get("/users").acting_as(&cashier).await.assert_forbidden();

    app.get(format!("/users/{}", cashier.id))
        .acting_as(&cashier)
        .await
        .assert_ok();

    app.get(format!("/users/{}", colleague.id))
        .acting_as(&cashier)
        .await
        .assert_forbidden();

    app.patch(format!("/users/{}", colleague.id))
        .acting_as(&cashier)
        .json(json!({
            "name": "Nouveau nom",
            "role": "cashier",
            "establishment_id": a.establishment.id,
            "is_active": false,
        }))
        .await
        .assert_forbidden();
    assert!(
        as_owner(async || User::find_or_fail(colleague.id).await)
            .await?
            .is_active
    );

    Ok(())
}
