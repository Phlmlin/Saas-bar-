-- Rôles PostgreSQL de l'application, à exécuter une fois par cluster avec un superuser :
--
--   psql -v owner_password='...' -v app_password='...' -f database/postgres/roles.sql
--
-- saas_bar_owner possède les tables et exécute les migrations (DB_MIGRATION_URL).
-- saas_bar_app sert les requêtes (DATABASE_URL) : ni superuser, ni BYPASSRLS, propriétaire de
-- rien, donc toujours soumis aux politiques RLS.

SELECT format('CREATE ROLE saas_bar_owner LOGIN PASSWORD %L', :'owner_password')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'saas_bar_owner') \gexec

SELECT format('CREATE ROLE saas_bar_app LOGIN PASSWORD %L', :'app_password')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'saas_bar_app') \gexec

ALTER ROLE saas_bar_owner NOSUPERUSER NOBYPASSRLS CREATEDB NOCREATEROLE;
ALTER ROLE saas_bar_app NOSUPERUSER NOBYPASSRLS NOCREATEDB NOCREATEROLE NOINHERIT;

-- Les tests se connectent en propriétaire puis basculent avec SET ROLE saas_bar_app.
GRANT saas_bar_app TO saas_bar_owner;
