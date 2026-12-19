use app::actions::tenancy;
use app::models::{Establishment, OrganizationStatus, Role, Shift, ShiftStatus, User};
use app::testing::as_owner;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::fixtures::{establishment_of, staff, tenant, tenant_with_status};

async fn opened(establishment: &Establishment, cashier: &User, opening_float_xaf: i64) -> laravel::Result<Shift> {
    as_owner(async || {
        create!(Shift {
            organization_id: establishment.organization_id,
            establishment_id: establishment.id,
            user_id: cashier.id,
            opening_float_xaf,
        })
        .await
    })
    .await
}

async fn reload(shift: &Shift) -> laravel::Result<Shift> {
    let id = shift.id;
    as_owner(async || Shift::find_or_fail(id).await).await
}

async fn shifts_of(establishment: &Establishment) -> laravel::Result<Vec<Shift>> {
    let id = establishment.id;
    as_owner(async || {
        Shift::query()
            .filter(Shift::establishment_id.eq(id))
            .order_by(Shift::id.asc())
            .get()
            .await
    })
    .await
}

fn count(cash: i64, mobile_money: i64, card: i64) -> serde_json::Value {
    json!({
        "declared_cash_xaf": cash,
        "declared_mobile_money_xaf": mobile_money,
        "declared_card_xaf": card,
    })
}

async fn refused(query: db::Query<'_>) -> bool {
    db::transaction(async |_| query.statement().await.map(|_| ()))
        .await
        .is_err()
}

#[laravel::test]
async fn a_cashier_opens_the_till_and_closes_it_blind(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;

    app.post(format!("/establishments/{}/shifts", a.establishment.id))
        .acting_as(&cashier)
        .json(json!({ "opening_float_xaf": 20000 }))
        .await
        .assert_redirect_to("/terrain");
    let shift = shifts_of(&a.establishment).await?.remove(0);
    assert_eq!(shift.status, ShiftStatus::Open);
    assert_eq!(shift.user_id, cashier.id);
    assert_eq!(shift.opening_float_xaf, 20000);

    app.get("/terrain")
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .equals("till.establishment_id", a.establishment.id)
        .equals("till.open.id", shift.id)
        .equals("till.open.opened_by", cashier.name.as_str())
        .missing("till.open.opening_float_xaf");

    // Nothing the count could be checked against reaches the closing screen.
    app.get(format!("/shifts/{}/closure/create", shift.id))
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .component("Shifts/Close")
        .equals("shift.id", shift.id)
        .missing("shift.opening_float_xaf")
        .missing("shift.expected_cash_xaf")
        .missing("shift.expected_mobile_money_xaf")
        .missing("shift.expected_card_xaf")
        .missing("shift.discrepancy_xaf")
        .missing("expected");

    let mut body = count(18000, 0, 0);
    body["closing_note"] = json!("  Un billet de 2 000 déchiré  ");
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&cashier)
        .json(body)
        .await
        .assert_redirect_to(format!("/shifts/{}", shift.id));

    let closed = reload(&shift).await?;
    assert_eq!(closed.status, ShiftStatus::Closed);
    assert_eq!(closed.declared_cash_xaf, Some(18000));
    assert_eq!(closed.expected_cash_xaf, Some(20000));
    assert_eq!(closed.expected_mobile_money_xaf, Some(0));
    assert_eq!(closed.expected_card_xaf, Some(0));
    assert_eq!(closed.discrepancy_xaf, Some(-2000));
    assert_eq!(closed.closing_note.as_deref(), Some("Un billet de 2 000 déchiré"));
    assert!(closed.closed_at.is_some());

    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .component("Shifts/Show")
        .equals("shift.discrepancy_xaf", -2000)
        .equals("shift.expected_cash_xaf", 20000)
        .equals("reviews", false);

    // The till is free again for the next shift.
    app.get("/terrain")
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .equals("till.open", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn the_server_works_out_the_gap_whatever_the_count(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    for (declared, expected_gap) in [
        (count(10000, 0, 0), 0),
        (count(10000, 1500, 0), 1500),
        (count(4000, 0, 1000), -5000),
    ] {
        let shift = opened(&a.establishment, &manager, 10000).await?;
        app.post(format!("/shifts/{}/closure", shift.id))
            .acting_as(&manager)
            .json(declared)
            .await
            .assert_redirect_to(format!("/shifts/{}", shift.id));
        assert_eq!(reload(&shift).await?.discrepancy_xaf, Some(expected_gap));
    }

    Ok(())
}

#[laravel::test]
async fn a_site_has_one_open_till_at_a_time(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let sister_site = establishment_of(&a.organization).await?;
    opened(&a.establishment, &cashier, 5000).await?;

    app.post(format!("/establishments/{}/shifts", a.establishment.id))
        .acting_as(&manager)
        .json(json!({ "opening_float_xaf": 1000 }))
        .await
        .assert_invalid_messages(&[(
            "opening_float_xaf",
            "Une caisse est déjà ouverte sur cet établissement.",
        )]);
    assert_eq!(shifts_of(&a.establishment).await?.len(), 1);

    // The database holds the rule too, while another site opens its own till.
    let sister_manager = staff(&sister_site, Role::Manager).await?;
    opened(&sister_site, &sister_manager, 0).await?;
    let (organization_id, establishment_id, manager_id) = (a.organization.id, a.establishment.id, manager.id);
    let duplicated = as_owner(async || {
        Ok(refused(db::query!(
            "INSERT INTO shifts (organization_id, establishment_id, user_id, opening_float_xaf)
             VALUES ({organization_id}, {establishment_id}, {manager_id}, 0)"
        ))
        .await)
    })
    .await?;
    assert!(duplicated);

    Ok(())
}

#[laravel::test]
async fn the_float_is_a_whole_positive_amount(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let url = format!("/establishments/{}/shifts", a.establishment.id);

    for float in [json!(-1), json!(1500.5), json!("vingt mille"), json!(null)] {
        app.post(&url)
            .acting_as(&cashier)
            .json(json!({ "opening_float_xaf": float }))
            .await
            .assert_invalid(&["opening_float_xaf"]);
    }
    assert!(shifts_of(&a.establishment).await?.is_empty());

    let shift = opened(&a.establishment, &cashier, 0).await?;
    for (field, amount) in [
        ("declared_cash_xaf", json!(-500)),
        ("declared_mobile_money_xaf", json!(12.5)),
        ("declared_card_xaf", json!(null)),
    ] {
        let mut body = count(0, 0, 0);
        body[field] = amount;
        app.post(format!("/shifts/{}/closure", shift.id))
            .acting_as(&cashier)
            .json(body)
            .await
            .assert_invalid(&[field]);
    }
    assert_eq!(reload(&shift).await?.status, ShiftStatus::Open);

    Ok(())
}

#[laravel::test]
async fn a_till_is_closed_only_once(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let shift = opened(&a.establishment, &cashier, 10000).await?;
    let url = format!("/shifts/{}/closure", shift.id);

    app.post(&url)
        .acting_as(&cashier)
        .json(count(9000, 0, 0))
        .await
        .assert_redirect();
    let closed = reload(&shift).await?;

    app.post(&url)
        .acting_as(&cashier)
        .json(count(10000, 0, 0))
        .await
        .assert_invalid_messages(&[("shift", "Cette caisse est déjà clôturée.")]);
    let after = reload(&shift).await?;
    assert_eq!(after.declared_cash_xaf, Some(9000));
    assert_eq!(after.discrepancy_xaf, Some(-1000));
    assert_eq!(after.closed_at, closed.closed_at);

    // Its closing form now leads to the recap.
    app.get(format!("/shifts/{}/closure/create", shift.id))
        .acting_as(&cashier)
        .await
        .assert_redirect_to(format!("/shifts/{}", shift.id));

    Ok(())
}

#[laravel::test]
async fn a_closed_shift_cannot_be_changed_even_in_sql(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let shift = opened(&a.establishment, &manager, 10000).await?;
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&manager)
        .json(count(8000, 0, 0))
        .await
        .assert_redirect();
    let id = shift.id;

    tenancy::set_context(Some(&manager)).await?;
    assert!(
        refused(db::query!(
            "UPDATE shifts SET declared_cash_xaf = 10000 WHERE id = {id}"
        ))
        .await
    );
    assert!(refused(db::query!("DELETE FROM shifts WHERE id = {id}")).await);

    as_owner(async || {
        assert!(refused(db::query!("UPDATE shifts SET discrepancy_xaf = 0 WHERE id = {id}")).await);
        assert!(refused(db::query!("DELETE FROM shifts WHERE id = {id}")).await);
        Ok(())
    })
    .await?;

    assert_eq!(reload(&shift).await?.discrepancy_xaf, Some(-2000));

    Ok(())
}

#[laravel::test]
async fn only_the_cashiers_and_the_manager_keep_the_till(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let shift = opened(&a.establishment, &cashier, 0).await?;
    let open_url = format!("/establishments/{}/shifts", a.establishment.id);

    for role in [Role::Server, Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;
        app.post(&open_url)
            .acting_as(&member)
            .json(json!({ "opening_float_xaf": 0 }))
            .await
            .assert_forbidden();
        app.post(format!("/shifts/{}/closure", shift.id))
            .acting_as(&member)
            .json(count(0, 0, 0))
            .await
            .assert_forbidden();
        app.get(format!("/shifts/{}/closure/create", shift.id))
            .acting_as(&member)
            .await
            .assert_forbidden();
    }

    // The owner reviews the tills but does not hold one.
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&a.owner)
        .json(count(0, 0, 0))
        .await
        .assert_forbidden();

    let stranger = staff(&b.establishment, Role::Cashier).await?;
    app.post(&open_url)
        .acting_as(&stranger)
        .json(json!({ "opening_float_xaf": 0 }))
        .await
        .assert_not_found();
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&stranger)
        .json(count(0, 0, 0))
        .await
        .assert_not_found();
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert_eq!(reload(&shift).await?.status, ShiftStatus::Open);

    Ok(())
}

#[laravel::test]
async fn the_owner_and_the_manager_review_the_closings(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let closed = opened(&a.establishment, &cashier, 10000).await?;
    app.post(format!("/shifts/{}/closure", closed.id))
        .acting_as(&cashier)
        .json(count(9500, 0, 0))
        .await
        .assert_redirect();
    opened(&a.establishment, &cashier, 5000).await?;
    let url = format!("/establishments/{}/shifts", a.establishment.id);

    for reviewer in [&manager, &a.owner] {
        app.get(&url)
            .acting_as(reviewer)
            .await
            .assert_inertia()
            .component("Shifts/Index")
            .has_count("closings", 2)
            .equals("closings.0.status", "open")
            .equals("closings.0.expected_total_xaf", serde_json::Value::Null)
            .equals("closings.1.discrepancy_xaf", -500)
            .equals("closings.1.opened_by", cashier.name.as_str());
    }
    app.get(format!("/shifts/{}", closed.id))
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("reviews", true);

    app.get("/shifts").acting_as(&manager).await.assert_redirect_to(&url);
    app.get(&url).acting_as(&cashier).await.assert_forbidden();
    app.get(&url)
        .acting_as(&staff(&b.establishment, Role::Manager).await?)
        .await
        .assert_not_found();
    app.get(&url).acting_as(&b.owner).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_cashier_sees_only_the_recaps_of_their_own_tills(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let colleague = staff(&a.establishment, Role::Cashier).await?;
    let manager = staff(&a.establishment, Role::Manager).await?;
    let shift = opened(&a.establishment, &colleague, 10000).await?;

    // Any cashier of the site may close the open till, then lands back on the floor.
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&cashier)
        .json(count(10000, 0, 0))
        .await
        .assert_redirect_to("/terrain");

    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&cashier)
        .await
        .assert_forbidden();
    for reviewer in [&colleague, &manager, &a.owner] {
        app.get(format!("/shifts/{}", shift.id))
            .acting_as(reviewer)
            .await
            .assert_inertia()
            .component("Shifts/Show");
    }

    Ok(())
}

#[laravel::test]
async fn a_read_only_account_closes_its_till_but_opens_no_new_one(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::ReadOnly).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let shift = opened(&a.establishment, &cashier, 15000).await?;

    app.get(format!("/shifts/{}/closure/create", shift.id))
        .acting_as(&cashier)
        .await
        .assert_inertia()
        .component("Shifts/Close");
    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&cashier)
        .json(count(15000, 0, 0))
        .await
        .assert_redirect_to(format!("/shifts/{}", shift.id));
    assert_eq!(reload(&shift).await?.discrepancy_xaf, Some(0));

    app.post(format!("/establishments/{}/shifts", a.establishment.id))
        .acting_as(&cashier)
        .json(json!({ "opening_float_xaf": 15000 }))
        .await
        .assert_forbidden();
    assert_eq!(shifts_of(&a.establishment).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_suspended_account_cannot_close_a_till(app: Application) -> laravel::Result<()> {
    let a = tenant_with_status(OrganizationStatus::Suspended).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let shift = opened(&a.establishment, &cashier, 0).await?;

    app.post(format!("/shifts/{}/closure", shift.id))
        .acting_as(&cashier)
        .json(count(0, 0, 0))
        .await
        .assert_forbidden();
    assert_eq!(reload(&shift).await?.status, ShiftStatus::Open);

    Ok(())
}

#[laravel::test]
async fn no_floor_screen_reveals_an_amount_while_the_till_is_open(app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let shift = opened(&a.establishment, &cashier, 25000).await?;
    let stored = reload(&shift).await?;
    assert_eq!(stored.expected_cash_xaf, None);
    assert_eq!(stored.discrepancy_xaf, None);

    // The keeper of the till is sent from the recap to the blind count.
    app.get(format!("/shifts/{}", shift.id))
        .acting_as(&cashier)
        .await
        .assert_redirect_to(format!("/shifts/{}/closure/create", shift.id));

    for role in [Role::Cashier, Role::Server, Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;
        app.get("/terrain")
            .acting_as(&member)
            .await
            .assert_inertia()
            .missing("till.open.opening_float_xaf")
            .missing("till.open.expected_cash_xaf")
            .missing("till.opening_float_xaf");
        app.get(format!("/establishments/{}/shifts", a.establishment.id))
            .acting_as(&member)
            .await
            .assert_forbidden();
        app.get("/shifts").acting_as(&member).await.assert_forbidden();
    }
    for role in [Role::Server, Role::Bar, Role::Kitchen] {
        let member = staff(&a.establishment, role).await?;
        app.get(format!("/shifts/{}", shift.id))
            .acting_as(&member)
            .await
            .assert_forbidden();
    }

    Ok(())
}
