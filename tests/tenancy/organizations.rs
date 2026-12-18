use app::models::{Organization, Role};
use laravel::testing::prelude::*;

use crate::fixtures::{staff, tenant};

#[laravel::test]
async fn each_user_sees_only_their_own_organization(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    tenant().await?;

    app.get("/organization")
        .acting_as(&a.owner)
        .await
        .assert_inertia()
        .component("Organization/Show")
        .equals("organization.id", a.organization.id);

    Ok(())
}

#[laravel::test]
async fn only_the_owner_updates_the_organization(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let form = json!({ "name": "Groupe Akanda", "owner_name": "Mme Ndong" });

    app.patch("/organization")
        .acting_as(&manager)
        .json(form.clone())
        .await
        .assert_forbidden();
    assert_eq!(
        Organization::find_or_fail(a.organization.id).await?.name,
        a.organization.name
    );

    app.patch("/organization")
        .acting_as(&a.owner)
        .json(form)
        .await
        .assert_redirect();
    assert_eq!(
        Organization::find_or_fail(a.organization.id).await?.name,
        "Groupe Akanda"
    );

    Ok(())
}
