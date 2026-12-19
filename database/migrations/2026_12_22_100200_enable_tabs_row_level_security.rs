use laravel::db::Transaction;

/// Tabs belong to one bar. Their history is only ever added to, signed by whoever records it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "REVOKE DELETE, TRUNCATE ON customer_tabs FROM saas_bar_app",
    "REVOKE UPDATE, DELETE, TRUNCATE ON tab_transactions FROM saas_bar_app",
    "ALTER TABLE customer_tabs ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY customer_tabs_tenant ON customer_tabs FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "ALTER TABLE tab_transactions ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY tab_transactions_tenant_select ON tab_transactions FOR SELECT
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "CREATE POLICY tab_transactions_tenant_insert ON tab_transactions FOR INSERT
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
            AND recorded_by_user_id = app_user_id()
        )",
];
