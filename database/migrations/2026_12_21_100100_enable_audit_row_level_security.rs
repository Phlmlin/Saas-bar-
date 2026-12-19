use laravel::db::Transaction;

/// The journal is read within the tenant and written only in the name of the signed-in user.
/// Manager approval reads a PIN hash through two narrow functions: the till's user may not read
/// the owner's row, and never gets a hash it did not ask to check.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "REVOKE UPDATE, DELETE, TRUNCATE ON audit_logs FROM saas_bar_app",
    "ALTER TABLE audit_logs ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY audit_logs_tenant_select ON audit_logs FOR SELECT
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "CREATE POLICY audit_logs_tenant_insert ON audit_logs FOR INSERT
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
            AND user_id = app_user_id()
        )",
    // Who may approve at this till: the organization's owners and the site's managers, active
    // and with a PIN. Names only.
    "CREATE FUNCTION pin_approvers()
        RETURNS TABLE (id bigint, name varchar, role varchar)
        LANGUAGE sql STABLE SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$
            SELECT id, name, role FROM users
            WHERE is_active AND pin_hash IS NOT NULL
                AND organization_id = app_organization_id()
                AND (role = 'owner' OR (role = 'manager' AND establishment_id = app_establishment_id()))
            ORDER BY role, name
        $$",
    "CREATE FUNCTION approver_pin_hash(approver bigint) RETURNS text
        LANGUAGE sql STABLE SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$
            SELECT pin_hash FROM users
            WHERE id = approver AND is_active
                AND organization_id = app_organization_id()
                AND (role = 'owner' OR (role = 'manager' AND establishment_id = app_establishment_id()))
        $$",
    "REVOKE ALL ON FUNCTION pin_approvers(), approver_pin_hash(bigint) FROM PUBLIC",
    "GRANT EXECUTE ON FUNCTION pin_approvers(), approver_pin_hash(bigint) TO saas_bar_app",
];
