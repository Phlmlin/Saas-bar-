use laravel::db::Transaction;

/// A till belongs to one bar: the organization sees all of its bars, local staff only theirs.
/// A shift is opened in the name of the user who opens it, and never deleted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "REVOKE DELETE, TRUNCATE ON shifts FROM saas_bar_app",
    "ALTER TABLE shifts ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY shifts_tenant_read ON shifts FOR SELECT
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "CREATE POLICY shifts_tenant_open ON shifts FOR INSERT
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
            AND user_id = app_user_id()
        )",
    "CREATE POLICY shifts_tenant_close ON shifts FOR UPDATE
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
];
