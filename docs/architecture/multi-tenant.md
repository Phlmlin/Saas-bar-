# Socle multi-tenant

Ce document décrit comment le code applique les règles d'isolation de `docs/cadrage/schema-postgresql.md`.

## Rattachement des comptes

| Rôle | `organization_id` | `establishment_id` |
| --- | --- | --- |
| `super_admin` | NULL | NULL |
| `owner` | obligatoire | NULL (pilote tous les sites de l'organisation) |
| `manager`, `cashier`, `server`, `bar`, `kitchen` | obligatoire | obligatoire |

La contrainte `users_role_scope_check` impose ce tableau en base. La clé étrangère composite
`(establishment_id, organization_id) -> establishments (id, organization_id)` empêche de rattacher
un employé au bar d'une autre organisation. Les tables locales des phases suivantes réutiliseront
le même couple de colonnes et la même clé composite.

`pin_hash` ne contient qu'un hachage bcrypt : le modèle hache toute valeur en clair à l'écriture,
et la contrainte `users_pin_hash_check` refuse une valeur qui n'a pas la forme d'un hachage.

## Isolation côté serveur

1. `Authenticate`, puis `ensure_tenant_user` : compte actif rattaché à une organisation.
2. `ensure_organization_access` : une organisation `suspended` n'accède à rien (une page visitée
   redirige vers `/subscription`, toute autre requête reçoit `403`), une organisation
   `read_only` peut lire mais pas écrire. La page `/subscription` et la déconnexion
   (`DELETE /session`) restent hors de ce middleware.
3. Les listes passent par les scopes `Establishment::visible_to` et `User::visible_to`.
4. Chaque enregistrement lié par la route passe par une `#[policy]`. Un enregistrement d'un autre
   tenant répond `404` (`Access::deny_as_not_found`) pour ne pas révéler qu'il existe.

L'espace `/admin` est réservé au `super_admin` (`ensure_super_admin`), qui n'a aucun accès
implicite aux routes des tenants.

## Validation d'un paiement d'abonnement

`POST /admin/organizations/{id}/subscriptions` (`actions::subscriptions::activate`) exige une
`idempotency_key` (UUID) que l'appelant génère une fois par soumission et renvoie telle quelle en
cas de double clic ou de nouvel essai. Dans une seule transaction, l'action :

1. verrouille la ligne `organizations` (`SELECT ... FOR UPDATE`) : une requête concurrente attend
   la fin de la première puis voit le paiement qu'elle a enregistré ;
2. cherche un paiement portant la même clé. Mêmes données : rejeu, l'abonnement existant est
   renvoyé sans aucune écriture. Données différentes ou autre organisation : `422` sur
   `idempotency_key` ;
3. refuse (`422` sur `reference`) une référence déjà enregistrée pour le même moyen de paiement.
   La référence est normalisée (espaces retirés, majuscules, vide devient `NULL`).

Les index uniques `subscription_payments_idempotency_key_unique` et
`subscription_payments_method_reference_unique` servent de dernier filet. Si l'un d'eux refuse
l'insertion, la transaction (un savepoint quand un appelant en a déjà ouvert une) est annulée,
puis l'action relit la ligne gagnante et applique les mêmes règles : jamais de `500`.

## Tables en ajout uniquement

La fonction `reject_append_only_change()` refuse `UPDATE`, `DELETE` et `TRUNCATE`.
`platform_audit_logs` l'utilise déjà. `audit_logs` (phase 4) et `stock_movements` (phase 2)
devront poser les mêmes triggers dans leur migration.

## RLS PostgreSQL (à faire avant la mise en production)

La RLS est reportée à une PR dédiée. Le pool de connexions de Laravel for Rust 0.4 réutilise les
connexions d'une requête à l'autre : la variable de tenant ne peut donc être posée qu'avec
`set_config('app.organization_id', ..., true)` dans une transaction propre à chaque requête.
Étapes prévues :

- un rôle PostgreSQL applicatif dédié, non superuser et non propriétaire des tables, avec
  `ALTER TABLE ... FORCE ROW LEVEL SECURITY` ;
- un middleware qui ouvre `db::transaction` autour de la requête et pose `app.organization_id`
  (et `app.establishment_id`) à partir de l'utilisateur connecté ;
- des politiques `USING (organization_id = current_setting('app.organization_id')::bigint)` ;
- un contournement explicite pour les migrations, les files d'attente et `/admin`.

Toutes les lectures métier passent déjà par `visible_to` et les policies, sans requête SQL brute,
ce qui permet d'ajouter la RLS sans toucher aux handlers.
