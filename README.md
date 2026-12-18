# SaaS Bar-Restaurant

Application web SaaS multi-établissements de gestion de bars et restaurants : supervision à distance, anti-coulage, caisse rapide, plan de tables, stocks, shifts et rôles, ardoises, bilans et mode hors-ligne.

Stack : [Laravel for Rust](https://laravel.com/rust/docs) (0.4), PostgreSQL, Inertia v3 + React + TypeScript, Tailwind CSS v4, Vite Plus, `lucide-react`.

Le cadrage fonctionnel et technique est dans [`docs/cadrage/`](docs/cadrage/). Les règles pour les agents de code sont dans [`AGENTS.md`](AGENTS.md) et `.agents/skills/`.

## Démarrage local

Prérequis : Rust 1.99 ou plus, Node.js 22.18 ou plus, PostgreSQL.

```shell
# Rôles PostgreSQL, une fois par cluster, avec un superuser
psql -v owner_password=secret -v app_password=secret -f database/postgres/roles.sql
psql -c "ALTER DATABASE laravel OWNER TO saas_bar_owner"

cp .env.example .env        # puis renseigner APP_KEY (base64 de 32 octets), DATABASE_URL et DB_MIGRATION_URL
npm install
laravel migrate --database migrator   # ou : cargo run -- migrate --database migrator
laravel dev                 # ou : npm run dev
```

Les migrations et les seeders passent toujours par la connexion `migrator` (propriétaire des
tables). L'application tourne avec `DATABASE_URL`, un rôle soumis à la RLS : voir
`docs/architecture/multi-tenant.md`.

L'application répond sur `http://127.0.0.1:8000`.

## Vérifications

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
```

La CI GitHub Actions (`.github/workflows/ci.yml`) lance ces mêmes contrôles sur chaque push et pull request, avec un PostgreSQL de service, et vérifie que la connexion d'exécution reste soumise à la RLS.
