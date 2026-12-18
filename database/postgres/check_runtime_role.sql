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

    IF (SELECT count(*) FROM organizations) + (SELECT count(*) FROM establishments)
        + (SELECT count(*) FROM users) + (SELECT count(*) FROM subscription_payments) > 0 THEN
        RAISE EXCEPTION 'Des lignes de tenant sont visibles sans contexte';
    END IF;

    RAISE NOTICE 'RLS active pour %', current_user;
END
$$;
