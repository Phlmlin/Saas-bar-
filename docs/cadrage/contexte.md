# Contexte & Cahier des Charges — Application SaaS de Gestion de Bar-Restaurant (Laravel Rust)

## 1. Vision & Périmètre du Projet
Concevoir et développer une application web SaaS **multi-établissements** dédiée à la gestion quotidienne et à la supervision à distance de bars et restaurants (1 établissement ou plusieurs sous un même compte propriétaire).

L'application met l'accent sur la **rapidité de prise de commande**, la **lutte contre le coulage (pertes et fraudes)**, le **suivi temps réel** pour le propriétaire et la **résilience réseau** (mode hors-ligne).

- **Devise principale :** FCFA (XAF).
- **Langue de l'interface :** Français.
- **Design & UI :** Interface professionnelle, sobre et lisible sur mobile, tablette et écran tactile de caisse. Utilisation exclusive d'icônes vectorielles (`lucide-react`), **aucun emoji** dans l'interface utilisateur.

### Règle de Paiement (Séparation stricte)
1. **Clients finaux du bar (Caisse) :** Les clients du bar **ne paient pas** via l'application web. Aucune passerelle de paiement en ligne côté caisse. Le caissier ou serveur enregistre uniquement le moyen de paiement utilisé sur place (*Espèces, Airtel Money, Moov Money, Carte bancaire, Ardoise* ou *Paiement mixte*) pour calculer le chiffre d'affaires, faire la clôture à l'aveugle et tracer l'anti-coulage.
2. **Propriétaires (Clients du SaaS) :** Paient un abonnement mensuel ou annuel en FCFA pour utiliser la plateforme, avec un nombre d'établissements autorisés selon leur forfait (ex. Solo 1 bar, Multi-Bars, Groupe).

---

## 2. Stack Technique Officielle & Règles Agents IA (Laravel Rust)
- **Backend :** Laravel Rust (`laravel new --rust`)
- **Base de données :** PostgreSQL
- **Temps réel / WebSockets :** Laravel Reverb (`live()` props pour la synchronisation instantanée salle / bar / cuisine / supervision patron)
- **Frontend :** Inertia v3 + React + TypeScript + Tailwind CSS v4 + Vite Plus
- **Icônes :** `lucide-react`

### Discipline stricte pour les agents de code
1. **Ne jamais deviner les API :** Ne jamais mélanger avec Laravel PHP ni inventer des signatures ou traits Rust.
2. **Documentation locale synchronisée :** Avant toute implémentation, localiser et lire la documentation Markdown exacte liée à `Cargo.lock` via :
   ```bash
   node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
   ```
   Consulter ensuite `<chemin>/documentation.md` et les guides correspondants.
3. **Guides internes :** Respecter scrupuleusement `AGENTS.md`, `CLAUDE.md` et les 8 guides dans `.agents/skills/` (`writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `queues-and-workflows`, `testing-laravel-rust-apps`, `inertia-frontend`, `upgrading-laravel-rust`).
4. **Architecture du code :**
   - Découpage propre par domaine métier.
   - Logique métier réutilisable isolée dans `src/actions/`.
   - Modèles `#[model]` avec requêtes typées vérifiées à la compilation, migrations *forward-only*, `#[policy]` et factory regroupés dans le même fichier.
   - Validation systématique des entrées via `#[laravel::input]` / `Valid` et `#[laravel::query]` / `Query`.
   - Autorisations vérifiées via `user.authorize(...)` et routes protégées par `#[laravel::auth::page(...)]`.
   - Tests HTTP full-stack isolés dans `tests/` avec `refresh_database`.
5. **Boucle de vérification obligatoire avant toute validation de tâche :**
   ```bash
   cargo test
   cargo fmt
   cargo clippy --all-targets
   npm run types:check
   npm run check
   ```

---

## 3. Les 3 Espaces & Rôles (RBAC)

### 3.1. Espace Super Admin (`/admin` — Totalement isolé)
Le Super Admin ne figure jamais dans la liste des employés d'un établissement.
- **Gestion des clients (Organisations & Établissements) :** Créer, modifier, suspendre ou réactiver un compte Propriétaire (Organisation) ; visualiser tous les établissements rattachés et ajuster leur limite de bars.
- **Plans, tarifs & promotions (FCFA) :** Créer et modifier les forfaits (Solo, Multi-Bars, Groupe), gérer les prix mensuels/annuels en FCFA, les périodes d'essai gratuites et les codes promo/remises.
- **Gestion & validation des abonnements :** Activer ou prolonger manuellement un abonnement (après réception d'un transfert Airtel Money, Moov Money ou espèces), gérer la période de grâce (3 jours par défaut) et déclencher le passage automatique en **mode lecture seule** en cas d'expiration.
- **Pilotage & support :** Tableau de bord global (MRR en FCFA, organisations actives, abonnements expirant bientôt), mode support en lecture seule (tracé) pour dépanner un client, et journal d'audit plateforme immuable.

### 3.2. Espace Propriétaire & Gérant
- **Propriétaire (Admin Organisation) :** Vue consolidée multi-établissements en temps réel, bilans financiers, alertes anti-coulage, configuration des tarifs, gestion des gérants/employés et suivi de son abonnement SaaS.
- **Gérant :** Gestion quotidienne d'un établissement (stocks, approvisionnements, inventaires), validation par PIN des annulations/remises sensibles, gestion des ardoises et contrôle des clôtures de caisse.

### 3.3. Espace Opérationnel (Terrain)
- **Serveur / Caissier :** Prise de commande rapide (table ou comptoir), suivi des commandes, encaissement par enregistrement du mode de paiement (incluant paiement mixte et partage d'addition), ouverture/clôture de shift et gestion des ardoises.
- **Barman / Cuisine :** Écran de préparation temps réel alimenté par Reverb, passage des bons de commande à « En préparation », « Prêt » ou « Servi ».

---

## 4. Contrôles Anti-Coulage & Opérations Métiers
- **Clôture de caisse à l'aveugle :** Le caissier saisit le montant physique compté par mode de paiement *avant* de voir le montant théorique attendu. L'écart (manquant ou excédent) est calculé et horodaté automatiquement.
- **PIN Gérant obligatoire :** Requis pour toute annulation d'article après envoi au bar/cuisine, suppression de ticket ou remise exceptionnelle, avec motif obligatoire.
- **Journal d'audit immuable :** Chaque action sensible est enregistrée de manière non modifiable (utilisateur, action, avant/après, montant, motif, horodatage).
- **Alertes temps réel (Reverb) :** Notification immédiate au propriétaire en cas d'écart de caisse, d'annulations répétées ou de stock critique.
- **Stocks & Unités :** Gestion adaptée aux bars/restaurants (achat en casiers/cartons, vente à la bouteille ou au verre), déstockage automatique et rapprochement stock théorique vs physique.
- **Ardoises (Crédits clients) :** Fiches clients réguliers avec plafond autorisé, rattachement de commandes et suivi des règlements partiels ou totaux.
- **Résilience & Mode Hors-Ligne :** Mise en cache locale (PWA / IndexedDB) du catalogue et des commandes en cours avec synchronisation automatique au retour de la connexion.

---

## 5. Modèle de Données Initial (PostgreSQL)

### Tables Plateforme (SaaS & Super Admin)
- `organizations` : comptes propriétaires, statut (actif, période de grâce, lecture seule, suspendu).
- `plans` : forfaits SaaS, prix en FCFA (mensuel/annuel), limite d'établissements.
- `subscriptions` : abonnement actif par organisation, dates de début/fin, fin de période de grâce.
- `subscription_payments` : historique des paiements d'abonnements validés (Airtel Money, Moov Money, Espèces, référence, validé par Super Admin).
- `promo_codes` : codes de réduction et mois offerts.
- `platform_audit_logs` : traces immuables des actions Super Admin.

### Tables Métiers (Isolées par `organization_id` et `establishment_id`)
- `establishments` : bars/restaurants rattachés à une organisation, paramètres locaux.
- `users` : employés, rôles RBAC, code PIN rapide pour bascule sur caisse partagée.
- `shifts` : sessions de caisse, fond initial, montants déclarés vs théoriques, écarts.
- `tables` : numéros/noms, zones (Salle, Terrasse, VIP), statut temps réel.
- `categories` & `products` : prix de vente (FCFA), coût d'achat, unités de stock, destination (Bar / Cuisine).
- `orders` & `order_items` : commandes, statut de préparation, serveur, motifs d'annulation.
- `payments` : enregistrement des paiements sur place (Espèces, Airtel Money, Moov Money, Carte, Ardoise, support du paiement mixte).
- `stock_movements` : entrées (achats), sorties (ventes), pertes/casses, inventaires.
- `customer_tabs` & `tab_transactions` : ardoises clients, plafonds et remboursements.
- `audit_logs` : journal anti-coulage immuable par établissement.

---

## 6. Découpage en 5 Phases (Pour le Coordinateur de Projet)
- **Phase 1 — Socle SaaS, Super Admin & Abonnements :** Initialisation Laravel Rust, multi-tenant (`organizations` / `establishments`), Auth/RBAC, espace `/admin`, gestion des plans FCFA, validation manuelle des abonnements et middleware de lecture seule après expiration.
- **Phase 2 — Catalogue, Stocks & Plan de Tables :** CRUD catégories/produits, gestion des unités (casier/bouteille/verre), mouvements de stock, alertes de seuil et plan de tables.
- **Phase 3 — POS, Temps Réel & Clôture à l'Aveugle :** Interface caisse rapide Inertia/React, enregistrement des paiements (incluant paiement mixte), écrans Bar/Cuisine via Reverb, ouverture et clôture de shift à l'aveugle.
- **Phase 4 — Anti-Coulage & Ardoises :** Validation PIN Gérant, journal d'audit immuable, alertes temps réel vers le propriétaire et module complet d'ardoises clients.
- **Phase 5 — Supervision Multi-Bars & Hors-Ligne :** Tableau de bord patron consolidé, bilans financiers exportables et synchronisation hors-ligne (PWA / IndexedDB).