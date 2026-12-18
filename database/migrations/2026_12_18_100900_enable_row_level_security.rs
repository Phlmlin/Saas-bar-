use laravel::db::Transaction;

/// Row level security for every tenant table. Requests run as `saas_bar_app`, which owns no table
/// and is never superuser, so these policies always apply to it. The migration role owns the
/// tables and is left out of RLS on purpose (no `FORCE`): migrations and the `SECURITY DEFINER`
/// functions below need to see every row.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}

const STATEMENTS: &[&str] = &[
    "DO $$
    BEGIN
        IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'saas_bar_app') THEN
            RAISE EXCEPTION 'Le rôle saas_bar_app n''existe pas : exécutez database/postgres/roles.sql avec un superuser.';
        END IF;
    END
    $$",
    // Privileges of the runtime role. Append-only tables never get UPDATE or DELETE.
    "GRANT USAGE ON SCHEMA public TO saas_bar_app",
    "GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO saas_bar_app",
    "GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO saas_bar_app",
    "REVOKE UPDATE, DELETE ON platform_audit_logs FROM saas_bar_app",
    "REVOKE INSERT, UPDATE, DELETE ON migrations FROM saas_bar_app",
    "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO saas_bar_app",
    "ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT ON SEQUENCES TO saas_bar_app",
    // The request context, posted by the `tenant_context` middleware with set_config(.., true).
    "CREATE FUNCTION app_setting(name text) RETURNS text
        LANGUAGE sql STABLE
        AS $$ SELECT NULLIF(current_setting(name, true), '') $$",
    "CREATE FUNCTION app_user_id() RETURNS bigint
        LANGUAGE sql STABLE
        AS $$ SELECT app_setting('app.user_id')::bigint $$",
    "CREATE FUNCTION app_organization_id() RETURNS bigint
        LANGUAGE sql STABLE
        AS $$ SELECT app_setting('app.organization_id')::bigint $$",
    "CREATE FUNCTION app_establishment_id() RETURNS bigint
        LANGUAGE sql STABLE
        AS $$ SELECT app_setting('app.establishment_id')::bigint $$",
    // Cross-tenant access needs the platform scope (posted under /admin only) and a user who really
    // is an active super admin, so it is always attributable to one.
    "CREATE FUNCTION app_is_platform_admin() RETURNS boolean
        LANGUAGE sql STABLE SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$
            SELECT COALESCE(app_setting('app.scope') = 'platform', false)
                AND EXISTS (
                    SELECT FROM users
                    WHERE id = app_user_id() AND role = 'super_admin' AND is_active
                )
        $$",
    // The session guard looks the user up before any context exists. These functions return only
    // the columns of `User`, and never the PIN hash, which no login needs: a column added to
    // `users` later doesn't leak through them.
    "CREATE FUNCTION auth_user_by_id(user_id bigint)
        RETURNS TABLE (
            id bigint, organization_id bigint, establishment_id bigint, name varchar, email varchar,
            phone varchar, password_hash varchar, pin_hash text, role varchar, is_active boolean,
            remember_token varchar, created_at timestamptz, updated_at timestamptz
        )
        LANGUAGE sql STABLE SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$
            SELECT id, organization_id, establishment_id, name, email, phone, password_hash,
                NULL::text, role, is_active, remember_token, created_at, updated_at
            FROM users WHERE id = user_id
        $$",
    "CREATE FUNCTION auth_user_for_login(login text)
        RETURNS TABLE (
            id bigint, organization_id bigint, establishment_id bigint, name varchar, email varchar,
            phone varchar, password_hash varchar, pin_hash text, role varchar, is_active boolean,
            remember_token varchar, created_at timestamptz, updated_at timestamptz
        )
        LANGUAGE sql STABLE SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$
            SELECT id, organization_id, establishment_id, name, email, phone, password_hash,
                NULL::text, role, is_active, remember_token, created_at, updated_at
            FROM users WHERE email = login LIMIT 1
        $$",
    "CREATE FUNCTION auth_set_remember_token(user_id bigint, token text) RETURNS void
        LANGUAGE sql SECURITY DEFINER
        SET search_path = public, pg_temp
        AS $$ UPDATE users SET remember_token = token WHERE id = user_id $$",
    "REVOKE ALL ON FUNCTION auth_user_by_id(bigint), auth_user_for_login(text), auth_set_remember_token(bigint, text) FROM PUBLIC",
    "GRANT EXECUTE ON FUNCTION auth_user_by_id(bigint), auth_user_for_login(text), auth_set_remember_token(bigint, text) TO saas_bar_app",
    // organizations: a tenant reads and edits its own row, never its billing state.
    "ALTER TABLE organizations ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY organizations_tenant_select ON organizations FOR SELECT
        USING (id = app_organization_id())",
    "CREATE POLICY organizations_tenant_update ON organizations FOR UPDATE
        USING (id = app_organization_id())
        WITH CHECK (id = app_organization_id())",
    "CREATE POLICY organizations_platform ON organizations FOR ALL
        USING (app_is_platform_admin())
        WITH CHECK (app_is_platform_admin())",
    "CREATE FUNCTION organizations_guard_billing() RETURNS trigger
        LANGUAGE plpgsql
        AS $$
        BEGIN
            IF (NEW.status IS DISTINCT FROM OLD.status
                OR NEW.max_establishments IS DISTINCT FROM OLD.max_establishments)
                AND current_user = 'saas_bar_app'
                AND NOT app_is_platform_admin() THEN
                RAISE EXCEPTION 'Seul l''espace /admin modifie l''état d''abonnement d''une organisation'
                    USING ERRCODE = 'insufficient_privilege';
            END IF;
            RETURN NEW;
        END;
        $$",
    "CREATE TRIGGER organizations_guard_billing
        BEFORE UPDATE ON organizations
        FOR EACH ROW EXECUTE FUNCTION organizations_guard_billing()",
    // establishments and users: the organization, narrowed to one site for local staff.
    "ALTER TABLE establishments ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY establishments_tenant ON establishments FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR id = app_establishment_id())
        )",
    "CREATE POLICY establishments_platform ON establishments FOR ALL
        USING (app_is_platform_admin())
        WITH CHECK (app_is_platform_admin())",
    "ALTER TABLE users ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY users_tenant ON users FOR ALL
        USING (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )
        WITH CHECK (
            organization_id = app_organization_id()
            AND (app_establishment_id() IS NULL OR establishment_id = app_establishment_id())
        )",
    "CREATE POLICY users_platform_select ON users FOR SELECT
        USING (app_is_platform_admin())",
    // Billing: tenants only read their own; writes come from the platform and name their admin.
    "ALTER TABLE subscriptions ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY subscriptions_tenant_select ON subscriptions FOR SELECT
        USING (organization_id = app_organization_id())",
    "CREATE POLICY subscriptions_platform ON subscriptions FOR ALL
        USING (app_is_platform_admin())
        WITH CHECK (app_is_platform_admin())",
    "ALTER TABLE subscription_payments ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY subscription_payments_tenant_select ON subscription_payments FOR SELECT
        USING (organization_id = app_organization_id())",
    "CREATE POLICY subscription_payments_platform_select ON subscription_payments FOR SELECT
        USING (app_is_platform_admin())",
    "CREATE POLICY subscription_payments_platform_insert ON subscription_payments FOR INSERT
        WITH CHECK (app_is_platform_admin() AND validated_by_admin_id = app_user_id())",
    "ALTER TABLE platform_audit_logs ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY platform_audit_logs_platform_select ON platform_audit_logs FOR SELECT
        USING (app_is_platform_admin())",
    "CREATE POLICY platform_audit_logs_platform_insert ON platform_audit_logs FOR INSERT
        WITH CHECK (app_is_platform_admin() AND admin_id = app_user_id())",
    // Catalogs: plans are public, promo codes belong to the platform.
    "ALTER TABLE plans ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY plans_select ON plans FOR SELECT USING (true)",
    "CREATE POLICY plans_platform ON plans FOR ALL
        USING (app_is_platform_admin())
        WITH CHECK (app_is_platform_admin())",
    "ALTER TABLE promo_codes ENABLE ROW LEVEL SECURITY",
    "CREATE POLICY promo_codes_platform ON promo_codes FOR ALL
        USING (app_is_platform_admin())
        WITH CHECK (app_is_platform_admin())",
];
