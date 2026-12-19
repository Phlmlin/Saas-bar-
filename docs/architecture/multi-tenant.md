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

## Établissements, équipe et codes PIN

- **Plafond du forfait** : `actions::establishments::open` verrouille la ligne `organizations`
  (`FOR UPDATE`) avant de compter les établissements, fermés compris, puis crée le site. Deux
  ouvertures simultanées ne dépassent donc jamais `max_establishments`.
- **Équipe** : le propriétaire crée tous les rôles locaux sur ses sites, le gérant seulement
  `cashier`, `server`, `bar` et `kitchen` sur le sien. `owner` et `super_admin` ne se créent
  jamais depuis l'application. Les e-mails sont uniques sur toute la plateforme alors que la RLS
  cache les comptes des autres tenants : l'index unique tranche, dans un savepoint, et renvoie
  un `422` sur `email`.
- **PIN** (`PUT|DELETE /users/{user}/pin`, `UserPolicy::manage_pin`) : 4 à 6 chiffres, haché en
  bcrypt, jamais renvoyé au navigateur (seulement `has_pin`). Le propriétaire gère le PIN de tout
  le personnel local ; le gérant, le sien et celui du personnel de terrain de son site, jamais
  celui d'un autre gérant ni du propriétaire ; le propriétaire et le gérant gèrent leur propre PIN.
- **Vérification** : `actions::pin::verify(user_id, pin)` relit `pin_hash` en base, sous la RLS
  de la requête, et refuse un compte inactif ou sans PIN. Aucune route ne l'utilise encore :
  la limitation des essais et la journalisation des échecs viendront avec elle.

## Catalogue

Chaque établissement a son propre catalogue et ses propres prix : `categories` et `products`
portent `organization_id` et `establishment_id`. Clés et contraintes :

- `categories` : FK composite vers `establishments (id, organization_id)`,
  `UNIQUE (id, establishment_id, organization_id)` et nom unique par établissement ;
- `products` : FK composite `(category_id, establishment_id, organization_id)` vers `categories`,
  si bien qu'un produit ne peut pas rejoindre la catégorie d'un autre site, et
  `UNIQUE (id, establishment_id, organization_id)` pour les futures commandes et mouvements de
  stock ;
- `sku` normalisé (espaces retirés, majuscules, vide devient `NULL`) et unique par établissement
  (index partiel) ;
- prix et coût `>= 0` en FCFA entiers, `pack_size >= 1`, `alert_threshold >= 0`.

`stock_quantity` n'est modifié par aucun formulaire : seuls les mouvements de stock le font.
`/catalog` ouvre le catalogue du site choisi, ou demande au propriétaire d'en choisir un.

## Stocks

`stock_movements` (en ajout uniquement) porte `organization_id`, `establishment_id` et une FK
composite `(product_id, establishment_id, organization_id)` vers `products` : un mouvement reste
dans le site de son produit. `quantity_delta` n'est jamais nul (`CHECK`).

`products.stock_quantity` est la somme des mouvements. `actions::stock` verrouille la ligne du
produit (`SELECT ... FOR UPDATE`), insère le mouvement puis applique `stock_quantity += delta`
dans la même transaction :

- `purchase` : casiers × `pack_size` + unités, quantité totale `> 0` ;
- `lose` : motif obligatoire, refusée si elle ferait passer le stock sous zéro ;
- `count` : l'écart (compté − théorique) est calculé côté serveur ; aucun mouvement si l'écart
  est nul. Un inventaire est validé ligne par ligne dans un savepoint : une ligne refusée
  annule les précédentes (la transaction de la requête n'est annulée que sur une erreur 500).

Le formulaire d'inventaire n'affiche jamais le stock théorique (comptage à l'aveugle). Les
futures ventes POS pourront rendre le stock négatif et lever une alerte, sans bloquer la caisse.
La conversion bouteille / dose au verre viendra avec la caisse.

Routes (propriétaire et gérant du site ; terrain `403`, autre site `404`) : `/stock` (choix du
site), `/establishments/{id}/stock-movements` (niveaux et journal), `.../purchases`,
`.../losses` et `.../inventories` (`create`, `store`). Aucune route de modification ni de
suppression.

## Plan de tables

`tables` porte `organization_id`, `establishment_id` et une FK composite vers
`establishments (id, organization_id)`. `UNIQUE (id, establishment_id, organization_id)` servira
de cible à `orders.table_id`. Le nom est unique par établissement sans tenir compte de la casse
(index `tables_establishment_name_unique` sur `(establishment_id, lower(name))`, vérifié aussi par
le handler pour renvoyer un `422`). La zone est un texte libre ; Salle, Terrasse et VIP sont
proposés.

`status` (`free`, `occupied`, `bill_requested`) ne change qu'avec les commandes : aucune route ne
le modifie avant la caisse. Seule une table libre peut être supprimée.

Routes : `/tables` (choix du site), `/establishments/{id}/tables` (`index`, `store`) et
`/tables/{id}` (`update`, `destroy`), réservées au propriétaire et au gérant du site (terrain
`403`, autre site `404`). Le caissier, le serveur et le gérant voient le plan de salle sur
`/terrain` ; le bar et la cuisine gardent leur écran.

## Sessions de caisse et clôture à l'aveugle

`shifts` suit la même isolation que `tables`. Une seule caisse est ouverte à la fois par
établissement (index unique partiel `shifts_one_open_per_establishment`, et verrou
`FOR UPDATE` sur l'établissement dans `actions::shifts::open` pour renvoyer un `422`). Le caissier
et le gérant du site ouvrent et clôturent la caisse ; le propriétaire et le gérant consultent les
clôtures (`/shifts`, `/establishments/{id}/shifts`, `/shifts/{id}`).

La clôture (`/shifts/{id}/closure`) est à l'aveugle : l'écran ne reçoit ni montant attendu ni fond
de caisse, et `/terrain` dit seulement si la caisse est ouverte. `actions::shifts::close` verrouille
le shift, calcule les montants attendus côté serveur puis l'écart (`total déclaré - total
attendu`). L'attendu en espèces vaut le fond de caisse plus les paiements en espèces du shift. Un shift clôturé est figé par le trigger `shifts_closed_are_final`, et le
rôle applicatif n'a pas `DELETE`.

Une organisation en lecture seule peut encore clôturer une caisse ouverte avant l'expiration
(middleware `ensure_organization_reachable`, qui ne bloque que la suspension), mais n'en ouvre pas
de nouvelle.

## Caisse rapide (POS)

`orders`, `order_items` et `payments` portent `organization_id` et `establishment_id` (le cadrage
ne les donnait pas à `order_items` : ajoutés pour la RLS et les FK composites). La caisse (`/pos`)
est réservée au caissier, au serveur et au gérant de leur site ; le bar et la cuisine reçoivent
`403`, une autre organisation `404`.

`actions::orders` fait foi pour les montants : chaque ligne est tarifée depuis le catalogue, les
totaux sont calculés côté serveur, chaque vente crée un mouvement `sale` (le stock peut passer en
négatif, l'alerte de seuil le signale). Chaque action tourne dans un savepoint : une ligne refusée
n'écrit rien, même si la transaction de la requête est validée sur un `422`.

Doubles écritures : une nouvelle commande porte `offline_client_id`, généré par le serveur à
l'affichage de la caisse et renvoyé tel quel ; un rejeu renvoie la commande existante (verrou sur la
caisse ouverte, index unique `(establishment_id, offline_client_id)` en dernier filet). Une tournée
ajoutée envoie `known_items`, le nombre de lignes affichées : un second envoi voit un autre nombre et
reçoit un `422`. L'encaissement verrouille la commande et refuse une commande déjà réglée ; les
paiements (un moyen, ou deux pour un paiement mixte) doivent égaler le total. Les ventes et la
clôture verrouillent la même ligne `shifts`, donc ne s'entremêlent pas ; l'attendu de clôture
additionne les `payments` du shift (espèces, Airtel + Moov, carte ; l'ardoise n'est pas de
l'argent en caisse).

## Temps réel et écrans bar / cuisine

- Un seul événement diffusé, `ServiceUpdated`, sur le canal privé `establishments.{id}.service`. Il est émis après validation de la transaction par chaque prise de commande, tournée, encaissement, demande d'addition et étape de préparation.
- Sa charge utile ne contient que `establishment_id` : aucun montant ni nom ne transite par Reverb. Chaque écran recharge alors ses props `live` (caisse : `orders`, `tables`, `ticket`, `till_open` ; plan de salle : `tables` ; écran de préparation : `tickets`) via un rechargement partiel qui repasse par le handler, la policy et la RLS de l'utilisateur.
- Autorisation du canal (`src/routes/channels.rs`, `follows_service`) : compte actif, rôle local, rattaché à cet établissement. Le propriétaire ne s'y abonne pas ; la supervision temps réel multi-sites viendra avec le tableau de bord consolidé.
- `/preparation` : écran bar (rôle `bar`), cuisine (rôle `kitchen`), le gérant choisit entre les deux. Une carte par commande, triée par ancienneté, sans aucun prix. Le chronomètre part de l'envoi des lignes à l'étape affichée ; il passe en ambre à 10 min et en rouge à 20 min.
- `POST /orders/{order}/preparation` (`station`, `from`) fait avancer d'une étape les lignes du poste qui sont à `from` : `pending` → `preparing` → `ready` → `served`. Nommer l'étape affichée rend un double appui sans effet. La commande suit : `ready` quand toutes ses lignes préparées sont prêtes, `served` quand tout est servi, retour à `sent` à la tournée suivante ; une commande déjà encaissée reste `paid`. Les produits sans destination (`none`) ne passent pas par ces écrans et ne bloquent pas ce statut.
- Sans clé Reverb (`VITE_REVERB_APP_KEY` vide), Echo n'est pas configuré : l'écran de préparation s'actualise alors toutes les 15 s.
- En local : `BROADCAST_CONNECTION=reverb`, `REVERB_APP_ID/KEY/SECRET` renseignés, puis lancer `reverb:start` et `queue:work` à côté de `serve`, et reconstruire les assets (`npm run build`) pour que Vite embarque la clé.

## Anti-coulage : PIN gérant et journal d'audit

- Corrections d'un ticket non encaissé, toujours avec un motif : `POST /orders/{order}/item-cancellations` (une ligne), `PUT /orders/{order}/discount` (remise sur toute la commande, inférieure à son montant), `POST /orders/{order}/cancellation` (suppression du ticket, qui reste en base au statut `cancelled`). Une commande encaissée n'est jamais corrigée.
- PIN gérant : exigé pour toute correction, y compris l'annulation d'une ligne encore `pending`. Chaque ligne part au bar ou en cuisine dès la commande (contexte : « toute annulation d'article après envoi ») et une ligne que personne n'a pointée sur l'écran de préparation peut avoir été servie ; c'est plus strict que la règle 3 du schéma, qui reste respectée. Le valideur est un gérant du site ou un propriétaire de l'organisation, choisi dans la liste `pin_approvers()` ; son hash est relu par `approver_pin_hash()` à chaque validation, jamais depuis la session.
- Un PIN erroné est journalisé (`pin.refused`) ; dix erreurs en une heure bloquent le PIN de ce valideur jusqu'à la fin de l'heure (limiteur par valideur).
- Stock : une ligne annulée avant le début de la préparation revient en stock (`cancellation_restock`) ; une ligne déjà commencée reste sortie (consommée).
- Journal `/audit-logs` en lecture seule : propriétaire (tous les sites, filtre par site) et gérant (son site). La clôture d'une caisse avec un écart non nul y inscrit `shift.discrepancy`.

## Supervision et alertes au propriétaire

- Événement `SupervisionUpdated` sur le canal privé `organizations.{id}.supervision`, autorisé aux propriétaires et gérants actifs de l'organisation (`supervises`). Charge utile : `organization_id` seul. Émis par les ventes, tournées, encaissements, corrections, clôtures et alertes.
- `/dashboard` (props `live`) : encaissé depuis minuit (Africa/Libreville, commandes mises sur ardoise exclues, remboursements d'ardoise inclus), somme des écarts des caisses clôturées depuis minuit, commandes non encaissées, alertes du jour, dix dernières alertes. Le propriétaire voit le site choisi ou tous ses sites ; le gérant, son site. Sans Reverb, actualisation toutes les 30 s.
- Les alertes sont des lignes de `audit_logs` (`actions::alerts::ALERTS`) : `shift.discrepancy`, `pin.refused`, `cancellations.repeated` (troisième annulation par la même personne depuis l'ouverture de la caisse, une seule alerte) `stock.critical` (vente qui fait passer un produit à son seuil d'alerte ; produits sans seuil exclus) et `tab.limit_override` (ardoise poussée au-delà de son plafond avec le PIN d'un gérant).

## Ardoises clients

- `customer_tabs` (fiche, plafond, solde) et `tab_transactions` (charges et remboursements, en ajout uniquement). Ouverture et modification par le propriétaire ou le gérant (`customer_tab.opened`, `customer_tab.limit_changed` au journal) ; consultation par la caisse et le service du site.
- Caisse : moyen « Ardoise » dans la modale d'encaissement, seul ou en paiement mixte. Le serveur verrouille l'ardoise, refuse une ardoise fermée ou d'un autre site, et refuse le dépassement du plafond sauf PIN d'un gérant (vérifié hors savepoint pour qu'un PIN faux reste au journal).
- Remboursement (`POST /customer-tabs/{id}/repayments`) par la caisse ou le gérant : caisse ouverte obligatoire (même verrou que les ventes et la clôture), montant au plus égal au solde, moyen hors ardoise ; il compte dans le montant attendu de la clôture à l'aveugle.

## Bilans financiers et export

- `/reports` (propriétaire et gérant) : période `from`/`to` (jours inclus, heure du Gabon), par défaut le mois en cours, bornée à aujourd'hui et 366 jours. Périmètre : le site choisi dans l'en-tête, sinon tous les sites visibles (le gérant : son site).
- Chiffres sommés par PostgreSQL (`actions::reports`) depuis `payments` (par moyen), `tab_transactions` (remboursements), `orders` (tickets et remises, comptés au jour du premier paiement) et `shifts` clôturés (écarts). Ventes = espèces + mobile money + carte + ardoise ; encaissé = espèces + mobile money + carte + remboursements d'ardoise.
- `/report-export` : même période et périmètre en CSV (séparateur `;`, BOM UTF-8, montants entiers en FCFA), une ligne par jour et par site puis le total ; les cellules qui commencent par `=`, `+`, `-` ou `@` sont neutralisées.

## Mode hors-ligne

- Une nouvelle commande prise sans réseau (ou dont l'envoi échoue sur une erreur réseau) est gardée dans IndexedDB (`resources/js/lib/offline.ts`) avec son `offline_client_id`, puis renvoyée automatiquement au retour du réseau et toutes les 20 s. Le serveur n'enregistre une clé qu'une fois : un renvoi ne vend jamais deux fois. La clé d'une commande hors-ligne est générée sur l'appareil (UUID v4 via `crypto.getRandomValues`, `crypto.randomUUID` n'existant pas en HTTP sur le réseau local).
- Le serveur revérifie tout au renvoi (caisse ouverte, table libre, produits actifs). Une commande refusée (422) reste affichée sur la caisse avec son motif jusqu'à ce que le personnel la retire ; une session expirée ou un serveur injoignable laisse la commande en attente.
- Tournées, encaissements, corrections, ardoises et clôtures exigent le réseau : ils dépendent de l'état de la commande côté serveur (`known_items`, totaux, PIN).
- Indicateur réseau permanent des écrans terrain : « En ligne », « Hors-ligne — X commandes en attente », « Synchronisation » ou « X commandes refusées ».
- `public/sw.js` (service worker, HTTPS ou localhost seulement) : ressources `/build` en cache, `/pos` et `/terrain` réseau d'abord avec leur dernière copie hors-ligne ; copies effacées dès qu'aucun utilisateur n'est connecté. `public/manifest.webmanifest` permet d'installer la caisse. En HTTP simple sur le réseau local, la file d'attente fonctionne mais une page fermée hors-ligne ne peut pas être rouverte.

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
   La référence est normalisée (espaces retirés, majuscules, vide devient `NULL`) ;
4. refuse (`422` sur `plan_id`) un forfait désactivé, et (`422` sur `reference`) un paiement
   Airtel Money, Moov Money ou virement sans référence. Seules les espèces s'en passent.

Le formulaire `GET /admin/organizations/{id}/subscriptions/create` reçoit sa clé du serveur
(`str::uuid()`) à chaque ouverture, dans un champ caché : un double clic ou un nouvel essai après
une erreur renvoie la même clé, alors qu'une nouvelle ouverture du formulaire en obtient une autre.
Le bouton reste désactivé pendant l'envoi. `paid_at` vaut l'heure de la validation.

Les index uniques `subscription_payments_idempotency_key_unique` et
`subscription_payments_method_reference_unique` servent de dernier filet. Si l'un d'eux refuse
l'insertion, la transaction (un savepoint quand un appelant en a déjà ouvert une) est annulée,
puis l'action relit la ligne gagnante et applique les mêmes règles : jamais de `500`.

## Tables en ajout uniquement

La fonction `reject_append_only_change()` refuse `UPDATE`, `DELETE` et `TRUNCATE`.
`platform_audit_logs` et `stock_movements` l'utilisent ; `audit_logs` (phase 4) devra poser les
mêmes triggers dans sa migration. Le rôle applicatif n'a ni `UPDATE` ni `DELETE` sur ces tables.

## RLS PostgreSQL

La base refuse elle-même l'accès inter-tenant, même si une requête oublie son filtre.

### Deux rôles, deux connexions

`database/postgres/roles.sql` (à exécuter une fois par cluster avec un superuser) crée :

| Rôle | Connexion | Usage |
| --- | --- | --- |
| `saas_bar_owner` | `migrator` (`DB_MIGRATION_URL`) | possède les tables, exécute migrations et seeders, crée les bases de test |
| `saas_bar_app` | `postgres` (`DATABASE_URL`) | sert les requêtes : ni superuser, ni `BYPASSRLS`, propriétaire de rien |

La RLS est activée sans `FORCE` : elle ne s'applique pas au propriétaire, ce qui laisse les
migrations de données et les fonctions `SECURITY DEFINER` voir toutes les lignes. L'isolation
repose donc sur le fait que l'application ne se connecte jamais en propriétaire.
`database/postgres/check_runtime_role.sql`, lancé par la CI avec `DATABASE_URL`, échoue si ce
n'est pas le cas.

`saas_bar_app` n'a que `SELECT` et `INSERT` sur `platform_audit_logs`, et seulement `SELECT` sur
`migrations`. Les droits par défaut donnent le CRUD sur toute nouvelle table : une migration de
table en ajout uniquement doit révoquer `UPDATE` et `DELETE`.

### Contexte par requête

Le middleware `tenant_context` (groupe `web`, avant Inertia) ouvre une transaction par requête
et pose, avec `set_config(..., true)` (`actions::tenancy::set_context`), `app.user_id`,
`app.organization_id` et `app.establishment_id` (personnel local seulement, vide pour un
propriétaire). Les variables sont toujours toutes réécrites et disparaissent à la fin de la
transaction : une connexion du pool ne transporte jamais le tenant d'une requête vers la suivante.
Un compte désactivé n'a aucun contexte. Une réponse 5xx annule la transaction.

`ensure_super_admin` ajoute `app.scope = 'platform'`, donc seulement sous `/admin`.
`app_is_platform_admin()` vérifie en base que `app.user_id` est un super_admin actif : un tenant
qui poserait le scope lui-même n'obtient rien.

Le garde de session cherche l'utilisateur avant que le contexte existe : `TenantUsers` passe par
les fonctions `SECURITY DEFINER` `auth_user_by_id`, `auth_user_for_login` et
`auth_set_remember_token`. Elles fixent `search_path = public, pg_temp`, sont retirées à `PUBLIC`
et exécutables par le seul rôle applicatif. Les deux recherches renvoient la liste explicite des
colonnes de `User`, sans `pin_hash` (toujours `NULL`) : une colonne ajoutée plus tard à `users` ne
sort pas par elles. Une vérification de PIN relit donc le hachage en base.

Les jobs et commandes qui touchent aux tables de tenant passent par `actions::tenancy::as_user`.
Une tâche planifiée qui changera `organizations.status` (expiration des abonnements) devra passer
par une fonction `SECURITY DEFINER` dédiée, le trigger ci-dessous la refusant sinon.

### Politiques

| Table | Tenant | Plateforme (`/admin`) |
| --- | --- | --- |
| `organizations` | lit et modifie sa ligne ; le trigger `organizations_guard_billing` refuse tout changement de `status` ou `max_establishments` | tout |
| `establishments` | son organisation, limitée à son site pour le personnel local | tout |
| `users` | son organisation, limitée à son site pour le personnel local | lecture |
| `subscriptions` | lecture | tout |
| `subscription_payments` | lecture | lecture ; insertion seulement si `validated_by_admin_id = app.user_id` |
| `platform_audit_logs` | rien | lecture ; insertion seulement si `admin_id = app.user_id` |
| `plans` | lecture (tout le monde) | tout |
| `promo_codes` | rien | tout |
| `categories`, `products` | son organisation, limitée à son site pour le personnel local | rien |
| `tables` | son organisation, limitée à son site pour le personnel local | rien |
| `stock_movements` | lecture et insertion dans son organisation, limitées à son site pour le personnel local ; insertion seulement si `user_id = app.user_id` | rien |

Limite : le rôle applicatif peut poser lui-même ses variables de session. La RLS protège contre un
filtre oublié dans le code, pas contre une injection SQL.

### Tests

Chaque test tourne en `saas_bar_app` (`SET LOCAL ROLE` dans `app::testing::runtime_role`) : la
suite entière vérifie donc que l'application fonctionne sous RLS. Les fixtures et les vérifications
d'état passent par `app::testing::as_owner`. `tests/tenancy/rls.rs` vérifie par du SQL brut, sans
filtre, que la base bloque les lectures et écritures inter-tenants, et qu'une table portant
`organization_id` sans RLS fait échouer la CI.
