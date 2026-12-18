use app::models::{Organization, PlatformAuditLog, Role, User};
use app::testing::as_owner;
use laravel::db;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::fixtures::{staff, super_admin, tenant};

#[laravel::test]
async fn staff_cannot_be_attached_to_another_tenants_establishment(_app: Application) -> laravel::Result<()> {
    // Database constraints hold for the owner too, which row level security doesn't filter.
    as_owner(async || {
        let a = tenant().await?;
        let b = tenant().await?;

        let crossed = create!(User::factory() {
            organization_id: a.organization.id,
            establishment_id: b.establishment.id,
            role: Role::Cashier,
        })
        .await;

        assert!(crossed.is_err());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn each_role_has_a_consistent_scope(_app: Application) -> laravel::Result<()> {
    // Database constraints hold for the owner too, which row level security doesn't filter.
    as_owner(async || {
        let a = tenant().await?;

        let owner_with_bar = create!(User::factory() {
            organization_id: a.organization.id,
            establishment_id: a.establishment.id,
            role: Role::Owner,
        })
        .await;
        assert!(owner_with_bar.is_err());

        let cashier_without_bar = create!(User::factory() {
            organization_id: a.organization.id,
            role: Role::Cashier,
        })
        .await;
        assert!(cashier_without_bar.is_err());

        let admin_in_tenant = create!(User::factory() {
            organization_id: a.organization.id,
            role: Role::SuperAdmin,
        })
        .await;
        assert!(admin_in_tenant.is_err());

        let admin = super_admin().await?;
        assert_eq!(admin.organization_id, None);
        assert_eq!(admin.establishment_id, None);
        // The super admin state must not leave a stray organization behind.
        assert_eq!(Organization::query().count().await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn pins_are_stored_hashed(_app: Application) -> laravel::Result<()> {
    // Database constraints hold for the owner too, which row level security doesn't filter.
    as_owner(async || {
        let a = tenant().await?;
        let cashier = staff(&a.establishment, Role::Cashier).await?;
        let mut cashier = User::find_or_fail(cashier.id).await?;

        laravel::model::update!(cashier { pin_hash: "4821" }).await?;

        let id = cashier.id;
        let stored = db::query!("SELECT pin_hash FROM users WHERE id = {id}")
            .scalar::<String>()
            .await?;
        assert_ne!(stored.as_deref(), Some("4821"));

        let cashier = User::find_or_fail(cashier.id).await?;
        let pin = cashier.pin_hash.expect("a stored PIN");
        assert!(hash::check("4821", &pin).await);

        let plain = db::query!("UPDATE users SET pin_hash = '4821' WHERE id = {id}")
            .update()
            .await;
        assert!(plain.is_err());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn platform_audit_logs_are_append_only(_app: Application) -> laravel::Result<()> {
    // Database constraints hold for the owner too, which row level security doesn't filter.
    as_owner(async || {
        let a = tenant().await?;
        let admin = super_admin().await?;
        let log = create!(PlatformAuditLog {
            admin_id: admin.id,
            organization_id: a.organization.id,
            action: "organization.suspended",
            payload: serde_json::json!({ "reason": "test" }),
        })
        .await?;

        let id = log.id;
        let updated = db::query!("UPDATE platform_audit_logs SET action = 'forged' WHERE id = {id}")
            .update()
            .await;
        assert!(updated.is_err());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn platform_audit_logs_cannot_be_deleted(_app: Application) -> laravel::Result<()> {
    // Database constraints hold for the owner too, which row level security doesn't filter.
    as_owner(async || {
        let admin = super_admin().await?;
        let log = create!(PlatformAuditLog {
            admin_id: admin.id,
            organization_id: None::<i64>,
            action: "plan.created",
            payload: serde_json::json!({}),
        })
        .await?;

        let id = log.id;
        let deleted = db::query!("DELETE FROM platform_audit_logs WHERE id = {id}")
            .delete()
            .await;
        assert!(deleted.is_err());

        Ok(())
    })
    .await
}
