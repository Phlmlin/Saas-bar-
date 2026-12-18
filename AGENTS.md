# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

## Projet : SaaS de gestion de bars et restaurants

Application multi-établissements (supervision à distance, anti-coulage, caisse rapide, tables, stocks, shifts et rôles, ardoises, bilans, mode hors-ligne). Le cadrage complet est dans `docs/cadrage/` et fait foi :

- `docs/cadrage/contexte.md` — périmètre, rôles (Super Admin, Propriétaire, Gérant, Terrain) et découpage en 5 phases.
- `docs/cadrage/schema-postgresql.md` — **source de vérité unique** des noms de tables, colonnes et enums. Ne pas renommer ni inventer d'identifiants.
- `docs/cadrage/design-system.md` — thèmes Terrain (sombre) et Pilotage (clair), couleurs sémantiques, écrans clés.

Règles non négociables :

- Interface en français. Montants en FCFA (XAF), stockés en entiers `BIGINT` sans centimes, jamais en flottant ; affichage via un helper unique `formatXaf` avec `tabular-nums`.
- Aucun emoji dans l'interface. Icônes uniquement via `lucide-react` avec `strokeWidth={1.75}`.
- Toute table métier porte `organization_id` (et `establishment_id` quand la donnée appartient à un établissement). Chaque requête est scopée par tenant et protégée par une `#[policy]`.
- `audit_logs`, `platform_audit_logs` et `stock_movements` sont en ajout uniquement : aucune route de mise à jour ni de suppression.
- Les clients du bar ne paient jamais en ligne : la caisse enregistre seulement le moyen de paiement utilisé sur place.
- Le backend fait toujours foi pour les calculs sensibles (écarts de caisse, PIN gérant, plafond d'ardoise).
- La logique métier réutilisable va dans `src/actions/`, organisée par domaine.

Avant de considérer une tâche terminée, lancer : `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`.
