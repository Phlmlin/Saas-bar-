use laravel::db::Transaction;

/// The catalog belongs to one bar: the organization sees all of its bars, local staff only theirs,
/// like `users` in `2026_12_18_100900_enable_row_level_security`. The platform has no access.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "ALTER TABLE categories ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY categories_tenant ON categories FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "ALTER TABLE products ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY products_tenant ON products FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
];
