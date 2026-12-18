use app::models::Role;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant};

#[laravel::test]
async fn an_owner_switches_between_their_sites(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let second = establishment_of(&a.organization).await?;

    app.put("/current-establishment")
        .acting_as(&a.owner)
        .json(json!({ "establishment_id": second.id }))
        .await
        .assert_redirect()
        .assert_session_has("current_establishment_id", second.id);

    app.put("/current-establishment")
        .acting_as(&a.owner)
        .json(json!({ "establishment_id": null }))
        .await
        .assert_redirect()
        .assert_session_missing("current_establishment_id");

    Ok(())
}

#[laravel::test]
async fn the_selected_site_is_shared_with_every_page(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let second = establishment_of(&a.organization).await?;

    app.get("/dashboard")
        .acting_as(&a.owner)
        .with_session(json!({ "current_establishment_id": second.id }))
        .await
        .assert_inertia()
        .equals("tenant.current_establishment_id", second.id);

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_select_another_organizations_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;

    app.put("/current-establishment")
        .acting_as(&a.owner)
        .json(json!({ "establishment_id": b.establishment.id }))
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn local_staff_cannot_leave_their_site(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    app.put("/current-establishment")
        .acting_as(&manager)
        .json(json!({ "establishment_id": a.establishment.id }))
        .await
        .assert_forbidden();

    Ok(())
}
