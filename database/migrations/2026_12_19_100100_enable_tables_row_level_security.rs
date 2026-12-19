use laravel::db::Transaction;

/// The floor plan belongs to one bar: the organization sees all of its bars, local staff only
/// theirs, like `products` in `2026_12_18_110200_enable_catalog_row_level_security`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "ALTER TABLE tables ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY tables_tenant ON tables FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
];
