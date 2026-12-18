//! The database itself keeps tenants apart: every query here is raw SQL without any tenant filter,
//! run as the runtime role, so only row level security stands between the tenants.

use app::actions::tenancy;
use app::models::{Role, TenantUsers, User};
use app::testing::as_owner;
use laravel::auth::UserProvider;
use laravel::db::{self, col};
use laravel::model::update;
use laravel::testing::prelude::*;

use crate::fixtures::{category, establishment_of, plan, product, staff, super_admin, tenant};

#[laravel::test]
async fn tests_run_as_the_restricted_runtime_role(_app: Application) -> laravel::Result<()> {
    let row = db::query!(
        "SELECT current_user AS role, rolsuper, rolbypassrls,
            (SELECT count(*) FROM pg_class c WHERE c.relowner = r.oid) AS owned
        FROM pg_roles r WHERE rolname = current_user"
    )
    .select_one()
    .await?
    .expect("current role");

    assert_eq!(row.try_get::<String>("role")?, "saas_bar_app");
    assert!(!row.try_get::<bool>("rolsuper")?);
    assert!(!row.try_get::<bool>("rolbypassrls")?);
    assert_eq!(row.try_get::<i64>("owned")?, 0);

    Ok(())
}

#[laravel::test]
async fn every_tenant_table_has_row_level_security(_app: Application) -> laravel::Result<()> {
    let unprotected = db::query!(
        "SELECT c.relname
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = 'public' AND c.relkind = 'r'
            AND (
                c.relname IN ('organizations', 'plans', 'promo_codes')
                OR EXISTS (
                    SELECT FROM pg_attribute a
                    WHERE a.attrelid = c.oid AND a.attname = 'organization_id' AND NOT a.attisdropped
                )
            )
            AND (NOT c.relrowsecurity OR NOT EXISTS (SELECT FROM pg_policy p WHERE p.polrelid = c.oid))"
    )
    .select()
    .await?;

    let names = unprotected
        .iter()
        .map(|row| row.try_get::<String>("relname"))
        .collect::<Result<Vec<_>, _>>()?;
    assert!(names.is_empty(), "tables without row level security: {names:?}");

    Ok(())
}

#[laravel::test]
async fn without_a_context_no_tenant_row_is_visible(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    staff(&a.establishment, Role::Cashier).await?;
    tenancy::set_context(None).await?;

    for table in [
        "organizations",
        "establishments",
        "users",
        "subscriptions",
        "subscription_payments",
        "categories",
        "products",
    ] {
        assert_eq!(count(table).await?, 0, "{table}");
    }

    Ok(())
}

#[laravel::test]
async fn a_tenant_reads_only_its_own_rows(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    staff(&b.establishment, Role::Cashier).await?;
    tenancy::set_context(Some(&a.owner)).await?;

    assert_eq!(ids("organizations").await?, [a.organization.id]);
    assert_eq!(ids("establishments").await?, [a.establishment.id]);
    assert_eq!(ids("users").await?, [a.owner.id]);

    let b_establishment = b.establishment.id;
    let leaked = db::query!("SELECT id FROM establishments WHERE id = {b_establishment}")
        .select()
        .await?;
    assert!(leaked.is_empty());

    Ok(())
}

#[laravel::test]
async fn a_tenant_cannot_write_into_another_tenant(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let cashier_b = staff(&b.establishment, Role::Cashier).await?;
    tenancy::set_context(Some(&a.owner)).await?;

    let (b_organization, b_establishment, a_establishment) =
        (b.organization.id, b.establishment.id, a.establishment.id);
    let cashier_id = cashier_b.id;

    let renamed = db::query!("UPDATE establishments SET name = 'Piraté' WHERE id = {b_establishment}")
        .update()
        .await?;
    assert_eq!(renamed, 0);
    let deleted = db::query!("DELETE FROM users WHERE id = {cashier_id}").delete().await?;
    assert_eq!(deleted, 0);
    let suspended = db::query!("UPDATE organizations SET name = 'Piraté' WHERE id = {b_organization}")
        .update()
        .await?;
    assert_eq!(suspended, 0);

    let planted = refused(db::query!(
        "INSERT INTO establishments (organization_id, name) VALUES ({b_organization}, 'Infiltré')"
    ))
    .await;
    assert!(planted, "a tenant inserted a row for another tenant");

    let moved = refused(db::query!(
        "UPDATE establishments SET organization_id = {b_organization} WHERE id = {a_establishment}"
    ))
    .await;
    assert!(moved, "a tenant moved its row into another tenant");

    as_owner(async || {
        assert_eq!(
            db::query!("SELECT name FROM establishments WHERE id = {b_establishment}")
                .scalar::<String>()
                .await?
                .as_deref(),
            Some(b.establishment.name.as_str())
        );
        assert_eq!(count_where_user(cashier_id).await?, 1);
        Ok(())
    })
    .await
}

#[laravel::test]
async fn local_staff_only_see_their_own_establishment(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let other_site = establishment_of(&a.organization).await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    let colleague = staff(&a.establishment, Role::Server).await?;
    staff(&other_site, Role::Server).await?;
    tenancy::set_context(Some(&cashier)).await?;

    assert_eq!(ids("establishments").await?, [a.establishment.id]);
    assert_eq!(ids("users").await?, [cashier.id, colleague.id]);

    Ok(())
}

#[laravel::test]
async fn a_tenant_cannot_change_its_own_billing(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let plan = plan().await?;
    tenancy::set_context(Some(&a.owner)).await?;
    let (organization_id, plan_id) = (a.organization.id, plan.id);

    let renamed = db::query!("UPDATE organizations SET name = 'Nouveau nom' WHERE id = {organization_id}")
        .update()
        .await?;
    assert_eq!(renamed, 1);

    assert!(
        refused(db::query!(
            "UPDATE organizations SET status = 'suspended' WHERE id = {organization_id}"
        ))
        .await
    );
    assert!(
        refused(db::query!(
            "UPDATE organizations SET max_establishments = 99 WHERE id = {organization_id}"
        ))
        .await
    );
    assert!(
        refused(db::query!(
            "INSERT INTO subscriptions (organization_id, plan_id, billing_cycle, starts_at, ends_at, grace_ends_at)
            VALUES ({organization_id}, {plan_id}, 'yearly', now(), now() + interval '1 year', now() + interval '1 year')"
        ))
        .await
    );

    Ok(())
}

#[laravel::test]
async fn the_platform_scope_needs_a_real_super_admin(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    tenant().await?;
    let admin = super_admin().await?;

    // Outside /admin, a super admin is a user without a tenant.
    tenancy::set_context(Some(&admin)).await?;
    assert_eq!(count("organizations").await?, 0);

    tenancy::enter_platform_scope().await?;
    assert_eq!(count("organizations").await?, 2);
    assert_eq!(count("establishments").await?, 2);

    // An owner who forges the platform scope gains nothing.
    tenancy::set_context(Some(&a.owner)).await?;
    tenancy::enter_platform_scope().await?;
    assert_eq!(ids("organizations").await?, [a.organization.id]);

    let disabled = as_owner(async || User::factory().super_admin().inactive().create().await).await?;
    tenancy::set_context(Some(&disabled)).await?;
    tenancy::enter_platform_scope().await?;
    assert_eq!(count("organizations").await?, 0);

    Ok(())
}

#[laravel::test]
async fn platform_writes_are_signed_by_the_acting_admin(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;
    let other_admin = super_admin().await?;
    tenancy::set_context(Some(&admin)).await?;
    tenancy::enter_platform_scope().await?;
    let (organization_id, other_id, admin_id) = (a.organization.id, other_admin.id, admin.id);

    assert!(
        refused(db::query!(
            "INSERT INTO platform_audit_logs (admin_id, organization_id, action, payload)
            VALUES ({other_id}, {organization_id}, 'forged', '{{}}')"
        ))
        .await
    );

    db::query!(
        "INSERT INTO platform_audit_logs (admin_id, organization_id, action, payload)
        VALUES ({admin_id}, {organization_id}, 'organization.viewed', '{{}}')"
    )
    .insert()
    .await?;

    let plan = plan().await?;
    let plan_id = plan.id;
    let subscription_id = db::query!(
        "INSERT INTO subscriptions (organization_id, plan_id, billing_cycle, starts_at, ends_at, grace_ends_at)
        VALUES ({organization_id}, {plan_id}, 'monthly', now(), now() + interval '1 month', now() + interval '1 month')
        RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .expect("subscription id");

    assert!(
        refused(db::query!(
            "INSERT INTO subscription_payments
                (organization_id, subscription_id, amount_xaf, payment_method, validated_by_admin_id, idempotency_key, paid_at)
            VALUES ({organization_id}, {subscription_id}, 1000, 'cash', {other_id}, gen_random_uuid(), now())"
        ))
        .await
    );

    Ok(())
}

#[laravel::test]
async fn a_new_context_replaces_the_previous_one(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let admin = super_admin().await?;

    tenancy::set_context(Some(&admin)).await?;
    tenancy::enter_platform_scope().await?;
    tenancy::set_context(Some(&a.owner)).await?;
    tenancy::set_context(None).await?;

    assert_eq!(count("organizations").await?, 0);

    Ok(())
}

async fn count(table: &str) -> laravel::Result<u64> {
    db::table(table).count().await
}

async fn ids(table: &str) -> laravel::Result<Vec<i64>> {
    db::table(table).order_by("id").pluck("id").await
}

async fn count_where_user(id: i64) -> laravel::Result<u64> {
    db::table("users").filter(col("id").eq(id)).count().await
}

/// Whether the database refused the statement. It runs in a savepoint so the test carries on.
async fn refused(query: db::Query<'_>) -> bool {
    db::transaction(async |_| query.statement().await.map(|_| ()))
        .await
        .is_err()
}

#[laravel::test]
async fn the_login_lookups_never_return_the_pin(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let cashier = staff(&a.establishment, Role::Cashier).await?;
    as_owner(async || {
        let mut cashier = User::find_or_fail(cashier.id).await?;
        update!(cashier { pin_hash: "4821" }).await?;
        Ok(())
    })
    .await?;

    let found = TenantUsers.find(&cashier.id).await?.expect("the session user");
    assert!(found.pin_hash.is_none());
    let found = TenantUsers
        .find_for_login(&cashier.email)
        .await?
        .expect("the login user");
    assert!(found.pin_hash.is_none());
    assert_eq!(found.id, cashier.id);

    Ok(())
}

#[laravel::test]
async fn the_security_definer_functions_are_locked_down(_app: Application) -> laravel::Result<()> {
    let functions = db::query!(
        "SELECT p.proname,
            p.proconfig @> ARRAY['search_path=public, pg_temp'] AS pinned,
            EXISTS (SELECT FROM aclexplode(p.proacl) a WHERE a.grantee = 0) AS public_execute,
            (
                SELECT string_agg(r.rolname, ',') FROM aclexplode(p.proacl) a JOIN pg_roles r ON r.oid = a.grantee
                WHERE a.privilege_type = 'EXECUTE' AND r.oid <> p.proowner
            ) AS grantees
        FROM pg_proc p
        WHERE p.proname IN ('auth_user_by_id', 'auth_user_for_login', 'auth_set_remember_token')"
    )
    .select()
    .await?;

    assert_eq!(functions.len(), 3);
    for function in functions {
        let name: String = function.try_get("proname")?;
        assert!(function.try_get::<bool>("pinned")?, "{name} has no fixed search_path");
        assert!(
            !function.try_get::<bool>("public_execute")?,
            "{name} is executable by PUBLIC"
        );
        assert_eq!(function.try_get::<String>("grantees")?, "saas_bar_app", "{name}");
    }

    Ok(())
}

#[laravel::test]
async fn the_catalog_stays_inside_its_tenant_and_site(_app: Application) -> laravel::Result<()> {
    let a = tenant().await?;
    let b = tenant().await?;
    let sister_site = establishment_of(&a.organization).await?;
    let a_beers = category(&a.establishment, "Bières").await?;
    let a_product = product(&a_beers, "Régab").await?;
    let sister_beers = category(&sister_site, "Bières").await?;
    let sister_product = product(&sister_beers, "Castel").await?;
    let b_beers = category(&b.establishment, "Bières").await?;
    let b_product = product(&b_beers, "Flag").await?;
    let manager = staff(&a.establishment, Role::Manager).await?;

    tenancy::set_context(Some(&a.owner)).await?;
    assert_eq!(ids("categories").await?, [a_beers.id, sister_beers.id]);
    assert_eq!(ids("products").await?, [a_product.id, sister_product.id]);

    tenancy::set_context(Some(&manager)).await?;
    assert_eq!(ids("categories").await?, [a_beers.id]);
    assert_eq!(ids("products").await?, [a_product.id]);

    let (b_product_id, b_organization, b_establishment, b_category) =
        (b_product.id, b.organization.id, b.establishment.id, b_beers.id);
    let repriced = db::query!("UPDATE products SET sale_price_xaf = 1 WHERE id = {b_product_id}")
        .update()
        .await?;
    assert_eq!(repriced, 0);
    assert!(
        refused(db::query!(
            "INSERT INTO products (organization_id, establishment_id, category_id, name, sale_price_xaf, destination, stock_unit)
            VALUES ({b_organization}, {b_establishment}, {b_category}, 'Infiltré', 1, 'bar', 'bouteille')"
        ))
        .await
    );

    Ok(())
}
