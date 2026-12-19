use laravel::db::Transaction;

/// Sales belong to one bar: the organization sees all of its bars, local staff only theirs.
/// Orders and their lines are never deleted, and a payment is signed by whoever records it and
/// can only be added.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "REVOKE DELETE, TRUNCATE ON orders, order_items FROM saas_bar_app",
    "REVOKE UPDATE, DELETE, TRUNCATE ON payments FROM saas_bar_app",
    "ALTER TABLE orders ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY orders_tenant ON orders FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "ALTER TABLE order_items ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY order_items_tenant ON order_items FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "ALTER TABLE payments ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY payments_tenant ON payments FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
            AND recorded_by_user_id = app_user_id()
        )",
];
