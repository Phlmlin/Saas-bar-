-- Vérifie, connecté avec DATABASE_URL (saas_bar_app), que la RLS s'applique vraiment à la
-- connexion d'exécution : psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f database/postgres/check_runtime_role.sql
DO $$
BEGIN
    IF (SELECT rolsuper OR rolbypassrls FROM pg_roles WHERE rolname = current_user) THEN
        RAISE EXCEPTION 'Le rôle % contourne la RLS (superuser ou BYPASSRLS)', current_user;
    END IF;

    IF EXISTS (SELECT FROM pg_class WHERE relowner = (SELECT oid FROM pg_roles WHERE rolname = current_user)) THEN
        RAISE EXCEPTION 'Le rôle % possède des tables : la RLS ne s''applique pas au propriétaire', current_user;
    END IF;

    -- Le rôle d'exécution reçoit par défaut les droits sur toute nouvelle table : une table de
    -- tenant oubliée par la RLS serait lisible par tous.
    IF EXISTS (
        SELECT FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname = 'public' AND c.relkind = 'r'
            AND EXISTS (
                SELECT FROM pg_attribute a
                WHERE a.attrelid = c.oid AND a.attname = 'organization_id' AND NOT a.attisdropped
            )
            AND (NOT c.relrowsecurity OR NOT EXISTS (SELECT FROM pg_policy p WHERE p.polrelid = c.oid))
    ) THEN
        RAISE EXCEPTION 'Une table portant organization_id n''a pas de RLS active avec une politique';
    END IF;

    IF (SELECT count(*) FROM organizations) + (SELECT count(*) FROM establishments)
        + (SELECT count(*) FROM users) + (SELECT count(*) FROM subscription_payments)
        + (SELECT count(*) FROM categories) + (SELECT count(*) FROM products)
        + (SELECT count(*) FROM shifts) + (SELECT count(*) FROM orders)
        + (SELECT count(*) FROM order_items) + (SELECT count(*) FROM payments)
        + (SELECT count(*) FROM audit_logs) + (SELECT count(*) FROM customer_tabs)
        + (SELECT count(*) FROM tab_transactions) > 0 THEN
        RAISE EXCEPTION 'Des lignes de tenant sont visibles sans contexte';
    END IF;

    RAISE NOTICE 'RLS active pour %', current_user;
END
$$;
