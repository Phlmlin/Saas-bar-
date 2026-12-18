use laravel::db::Transaction;

/// Stock movements follow the catalog: the organization sees all of its bars, local staff only
/// theirs. A movement is always signed by the user who records it, and the runtime role may only
/// read and add rows.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "REVOKE UPDATE, DELETE, TRUNCATE ON stock_movements FROM saas_bar_app",
    "ALTER TABLE stock_movements ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY stock_movements_tenant ON stock_movements FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
            AND user_id = app_user_id()
        )",
];
