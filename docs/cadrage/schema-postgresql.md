# Schéma PostgreSQL & Règles Multi-Tenant — SaaS Bar-Restaurant (Laravel Rust)

Ce document est la **source de vérité unique** pour les noms de tables, colonnes, relations, types (`enum`) et règles d'isolation des données. Tous les agents travaillant en parallèle doivent respecter exactement ces identifiants.

---

## 1. Conventions Générales PostgreSQL & Laravel Rust
- **Identifiants primaires :** `BIGINT` auto-incrémenté via `table.id()` de Laravel Rust (`BIGSERIAL`), `i64` côté modèles. `UUID` est réservé aux clés d'idempotence (`subscription_payments.idempotency_key`, `orders.offline_client_id`).
- **Montants financiers :** Toujours stockés en **entiers (`BIGINT`)** représentant directement les **FCFA (XAF)** (pas de centimes, aucun type `FLOAT`).
- **Dates & Heures :** `TIMESTAMPTZ` (UTC en base, formatage local côté frontend).
- **Migrations :** Strictement *forward-only* selon les conventions `database-and-models` de Laravel Rust.
- **Isolation Multi-Tenant :**
  - Toute table métier **DOIT** contenir `organization_id` (et `establishment_id` dès que la donnée appartient à un bar précis).
  - Chaque requête métier doit être scopée par `organization_id` / `establishment_id` et protégée par une `#[policy]`.
- **Immuabilité Anti-Coulage :** Les tables `audit_logs`, `platform_audit_logs` et `stock_movements` sont en **ajout uniquement (append-only)** : aucune route `UPDATE` ou `DELETE` autorisée.

---

## 2. Tables Plateforme (Espace Super Admin `/admin`)

### `organizations`
- `id`, `name`, `owner_name`, `phone`, `email`
- `status` : `enum('trial', 'active', 'grace_period', 'read_only', 'suspended')`
- `max_establishments` : `INTEGER` (hérité du plan ou surchargé par le Super Admin)
- `created_at`, `updated_at`

### `plans`
- `id`, `name` (ex. Solo, Multi-Bars, Groupe), `slug`
- `price_monthly_xaf` : `BIGINT`
- `price_yearly_xaf` : `BIGINT`
- `max_establishments` : `INTEGER`
- `is_active` : `BOOLEAN`
- `created_at`, `updated_at`

### `subscriptions`
- `id`, `organization_id` (FK), `plan_id` (FK)
- `billing_cycle` : `enum('monthly', 'yearly')`
- `starts_at` : `TIMESTAMPTZ`
- `ends_at` : `TIMESTAMPTZ`
- `grace_ends_at` : `TIMESTAMPTZ` (`ends_at + 3 jours`)
- `status` : `enum('active', 'grace_period', 'expired', 'cancelled')`
- `created_at`, `updated_at`

### `subscription_payments`
- `id`, `organization_id` (FK), `subscription_id` (FK)
- `amount_xaf` : `BIGINT`
- `payment_method` : `enum('airtel_money', 'moov_money', 'cash', 'bank_transfer')`
- `reference` : `TEXT` (numéro de transaction, nullable, normalisé : sans espaces autour, en majuscules ; `UNIQUE (payment_method, reference) WHERE reference IS NOT NULL`)
- `validated_by_admin_id` : `FK -> users.id`
- `idempotency_key` : `UUID NOT NULL UNIQUE` (clé d'idempotence générée une fois par soumission du formulaire de validation)
- `paid_at` : `TIMESTAMPTZ`, `created_at`

### `promo_codes`
- `id`, `code` (UNIQUE), `discount_percent` (`INTEGER`, nullable), `free_months` (`INTEGER`, nullable)
- `max_uses`, `current_uses`, `expires_at`, `is_active`

### `platform_audit_logs` *(Append-only)*
- `id`, `admin_id` (FK), `organization_id` (FK, nullable), `action`, `payload` (`JSONB`), `created_at`

---

## 3. Tables Métiers (Multi-Établissements)

### `establishments`
- `id`, `organization_id` (FK)
- `name`, `city`, `address`, `phone`
- `currency` : `TEXT DEFAULT 'XAF'`
- `is_active` : `BOOLEAN DEFAULT true`
- `created_at`, `updated_at`

### `users`
- `id`, `organization_id` (FK, nullable uniquement pour `super_admin`), `establishment_id` (FK, nullable pour `super_admin` et `owner`)
- `name`, `email` (UNIQUE), `phone`, `password_hash`
- `pin_hash` : `TEXT` (code PIN 4 à 6 chiffres pour bascule rapide en caisse et validation Gérant)
- `role` : `enum('super_admin', 'owner', 'manager', 'cashier', 'server', 'bar', 'kitchen')`
- `is_active` : `BOOLEAN DEFAULT true`
- `created_at`, `updated_at`

### `shifts` (Sessions de caisse & Clôture à l'aveugle)
- `id`, `organization_id` (FK), `establishment_id` (FK), `user_id` (FK)
- `status` : `enum('open', 'closed')`
- `opening_float_xaf` : `BIGINT` (fond de caisse initial)
- `declared_cash_xaf` : `BIGINT` (saisi à l'aveugle par le caissier)
- `declared_mobile_money_xaf` : `BIGINT`
- `declared_card_xaf` : `BIGINT`
- `expected_cash_xaf` : `BIGINT` (calculé côté serveur à la clôture)
- `expected_mobile_money_xaf` : `BIGINT`
- `expected_card_xaf` : `BIGINT`
- `discrepancy_xaf` : `BIGINT` (`declared_total - expected_total`)
- `closing_note` : `TEXT` (nullable, commentaire saisi à la clôture)
- `opened_at`, `closed_at` : `TIMESTAMPTZ`
- Montants déclarés, attendus, écart, commentaire et `closed_at` à `NULL` tant que le shift est `open`, tous renseignés (montants `>= 0`) une fois `closed` ; `opening_float_xaf >= 0`
- Une seule caisse ouverte par établissement : `UNIQUE (establishment_id) WHERE status = 'open'`
- Un shift `closed` est figé (trigger refusant `UPDATE` et `DELETE`) ; FK composite `(establishment_id, organization_id) -> establishments`, `UNIQUE (id, establishment_id, organization_id)` (cible de `orders.shift_id` et `payments.shift_id`)

### `tables`
- `id`, `organization_id` (FK), `establishment_id` (FK)
- `name` (ex. Table 1, VIP 2), `zone` (texte libre non vide, 50 caractères au plus ; Salle, Terrasse, VIP proposés par défaut), `capacity` (`INTEGER`, nullable, `>= 1`)
- `status` : `enum('free', 'occupied', 'bill_requested')`, défaut `free`
- `created_at`, `updated_at` : `TIMESTAMPTZ`
- FK composite `(establishment_id, organization_id) -> establishments`, `UNIQUE (id, establishment_id, organization_id)` (cible de `orders.table_id`), nom unique par établissement sans tenir compte de la casse : `UNIQUE (establishment_id, lower(name))`

### `categories` & `products`
- `categories` : `id`, `organization_id`, `establishment_id`, `name`, `sort_order`, `created_at`, `updated_at` (`TIMESTAMPTZ`)
  - `UNIQUE (id, establishment_id, organization_id)`, `UNIQUE (establishment_id, name)`
- `products` :
  - `id`, `organization_id`, `establishment_id`, `category_id` (FK)
  - `name`, `sku`
  - `sale_price_xaf` : `BIGINT`, `cost_price_xaf` : `BIGINT`
  - `destination` : `enum('bar', 'kitchen', 'none')`
  - `stock_unit` : `TEXT` (bouteille, verre, plat), `pack_size` : `INTEGER` (ex. 12 ou 24 pour un casier)
  - `doses_per_unit` : `INTEGER NOT NULL DEFAULT 1` (`1..1000`) : verres servis par bouteille pour un produit vendu au verre. Son stock est alors compté en verres : une bouteille reçue ajoute `doses_per_unit` verres, chaque verre vendu en retire un
  - `stock_quantity` : `NUMERIC(10, 2)`, `alert_threshold` : `NUMERIC(10, 2)`
  - `is_active` : `BOOLEAN DEFAULT true`
  - `created_at`, `updated_at` : `TIMESTAMPTZ`
  - FK composite `(category_id, establishment_id, organization_id) -> categories`, `UNIQUE (id, establishment_id, organization_id)`
  - `sku` normalisé (sans espaces autour, majuscules, vide = `NULL`), `UNIQUE (establishment_id, sku) WHERE sku IS NOT NULL`
  - Contrôles : `sale_price_xaf >= 0`, `cost_price_xaf >= 0`, `pack_size >= 1`, `alert_threshold >= 0`. `stock_unit` limité pour l'instant à `bouteille`, `verre`, `plat` (conversion bouteille/dose prévue avec le module de stock).

### `orders` & `order_items`
- `orders` :
  - `id`, `organization_id`, `establishment_id`, `shift_id` (FK), `table_id` (FK, nullable pour comptoir), `server_id` (FK -> `users.id`)
  - `order_number` : `TEXT` (numéro lisible, recommence à `001` à chaque session de caisse ; `UNIQUE (shift_id, order_number)`)
  - `status` : `enum('open', 'sent', 'ready', 'served', 'paid', 'cancelled')`
  - `subtotal_xaf`, `discount_xaf`, `total_xaf` : `BIGINT` (`>= 0`, `total = subtotal - discount`), calculés côté serveur depuis les prix du catalogue
  - `offline_client_id` : `UUID` (clé d'idempotence pour la synchronisation hors-ligne)
  - `created_at`, `updated_at`
  - FK composites `(shift_id, establishment_id, organization_id) -> shifts` et `(table_id, establishment_id, organization_id) -> tables`, `UNIQUE (id, establishment_id, organization_id)` (cible de `order_items` et `payments`)
  - Une seule commande non réglée par table : `UNIQUE (table_id) WHERE table_id IS NOT NULL AND status NOT IN ('paid', 'cancelled')`
- `order_items` :
  - `id`, `organization_id`, `establishment_id`, `order_id` (FK), `product_id` (FK)
  - `quantity` : `INTEGER` (`>= 1`), `unit_price_xaf` : `BIGINT`, `total_xaf` : `BIGINT` (`= quantity * unit_price_xaf`)
  - `prep_status` : `enum('pending', 'preparing', 'ready', 'served', 'cancelled')`
  - `cancelled_by_user_id` (FK, nullable), `approved_by_manager_id` (FK, nullable), `cancellation_reason` (`TEXT`, nullable)
  - `created_at`, `updated_at` (chronomètre des écrans Bar / Cuisine)
  - FK composites vers `orders` et `products` sur `(…, establishment_id, organization_id)`

### `payments` *(Enregistrement uniquement — aucun paiement en ligne client — ajout uniquement)*
- `id`, `organization_id`, `establishment_id`, `order_id` (FK), `shift_id` (FK), `recorded_by_user_id` (FK)
- `method` : `enum('cash', 'airtel_money', 'moov_money', 'card', 'tab')`
- `amount_xaf` : `BIGINT` (`> 0`) *(deux lignes au plus par commande pour le paiement mixte ; leur somme égale `orders.total_xaf`)*
- `reference` : `TEXT` (nullable)
- `created_at`
- `shift_id` est la caisse ouverte au moment de l'encaissement ; FK composites vers `orders` et `shifts`. Trigger refusant `UPDATE`, `DELETE` et `TRUNCATE`

### `stock_movements` *(Append-only)*
- `id`, `organization_id`, `establishment_id`, `product_id` (FK), `user_id` (FK)
- `type` : `enum('purchase', 'sale', 'loss', 'inventory_adjustment', 'cancellation_restock')`
- `quantity_delta` : `NUMERIC(10, 2)` (positif ou négatif)
- `reason` : `TEXT`, `created_at`

### `customer_tabs` & `tab_transactions` (Ardoises)
- `customer_tabs` : `id`, `organization_id`, `establishment_id`, `customer_name`, `phone`, `credit_limit_xaf` (`BIGINT`), `current_balance_xaf` (`BIGINT`), `is_active`
- `tab_transactions` : `id`, `customer_tab_id` (FK), `order_id` (FK, nullable), `type` (`enum('charge', 'repayment')`), `amount_xaf` (`BIGINT`), `payment_method` (nullable), `recorded_by_user_id` (FK), `created_at`
- Précisions d'implémentation (PR 16) : `customer_tabs` porte `created_at`, `updated_at`, `CHECK (credit_limit_xaf >= 0)`, `CHECK (current_balance_xaf >= 0)`, nom non vide, `UNIQUE (id, establishment_id, organization_id)`. `tab_transactions` porte aussi `organization_id`, `establishment_id` et `shift_id` (FK nullable, la caisse où la charge ou le remboursement a eu lieu), avec FK composites vers `customer_tabs`, `orders` et `shifts` ; `amount_xaf > 0` ; `payment_method` dans (`cash`, `airtel_money`, `moov_money`, `card`) ; une charge a `order_id` et pas de moyen, un remboursement a un moyen, un `shift_id` et pas de commande. Table en ajout uniquement (triggers) ; RLS : lecture dans le tenant, insertion seulement si `recorded_by_user_id = app_user_id()`.
- Idempotence des remboursements (PR 20) : colonne `idempotency_key` (`UUID`, nullable) sur `tab_transactions`, générée par la caisse une fois par remboursement et renvoyée telle quelle en cas de nouvel essai. Index unique partiel `(organization_id, idempotency_key) WHERE idempotency_key IS NOT NULL` et `CHECK (type = 'repayment' OR idempotency_key IS NULL)` : les charges n'en portent pas (elles sont protégées par le verrou de leur commande), les lignes antérieures restent à NULL. Rejeu identique = ligne existante renvoyée sans écriture ; même clé avec une autre ardoise, un autre montant ou un autre moyen = 422 ; conflit 23505 = savepoint annulé puis relecture, jamais 500.
- Plafond vérifié côté serveur sous verrou de l'ardoise ; un dépassement exige le PIN d'un gérant et écrit `tab.limit_override` (alerte). Une commande mise sur l'ardoise crée un `payments` de méthode `tab` (hors chiffre encaissé et hors clôture) et une ligne `charge` ; un remboursement entre dans la caisse ouverte et compte dans le montant attendu de sa clôture.

### `audit_logs` *(Append-only — Anti-Coulage)*
- `id`, `organization_id` (FK), `establishment_id` (FK), `user_id` (FK), `approved_by_user_id` (FK, nullable)
- `action` : `TEXT` (ex. `order_item.cancelled`, `order.discounted`, `shift.discrepancy`, `tab.limit_override`)
- `entity_type`, `entity_id`, `amount_xaf` (`BIGINT`, nullable)
- `before_data` (`JSONB`), `after_data` (`JSONB`), `reason` (`TEXT`)
- `created_at`
- `establishment_id` nullable (FK composite `(establishment_id, organization_id) -> establishments`) pour les futurs événements d'organisation ; `before_data`, `after_data`, `reason` nullables. Triggers refusant `UPDATE`, `DELETE`, `TRUNCATE` ; RLS : lecture dans le tenant, insertion seulement si `user_id = app_user_id()`
- Actions enregistrées : `order_item.cancelled`, `order.discounted`, `order.cancelled` (suppression de ticket), `shift.discrepancy` (écart non nul à la clôture, montant signé), `pin.refused` (code PIN gérant erroné, `entity_id` = gérant visé), `cancellations.repeated` (alerte : 3e annulation d'une même personne pendant la session de caisse), `stock.critical` (alerte : vente atteignant le seuil d'alerte)
- Validation PIN : fonctions `SECURITY DEFINER` `pin_approvers()` (id, nom, rôle des propriétaires et des gérants du site ayant un PIN) et `approver_pin_hash(bigint)` ; le hash est toujours relu en base au moment de la validation

---

## 4. Règles d'Intégrité Critiques
1. **Lecture seule automatique :** Si `organizations.status = 'read_only'`, un middleware bloque toutes les mutations (`POST`, `PUT`, `PATCH`, `DELETE`) sur les tables métiers, tout en autorisant la consultation des bilans et l'accès à la page d'abonnement.
2. **Idempotence hors-ligne :** La colonne `orders.offline_client_id` possède une contrainte `UNIQUE` par établissement pour éviter tout doublon lors d'une resynchronisation réseau.
3. **Validation PIN :** Toute annulation d'un `order_item` dont `prep_status != 'pending'` exige un `approved_by_manager_id` valide (rôle `manager` ou `owner`) et crée automatiquement une entrée dans `audit_logs`.