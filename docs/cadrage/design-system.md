# Système de Design & Ergonomie — SaaS Bar-Restaurant (Laravel Rust)

Ce guide définit l'identité visuelle et les règles d'ergonomie pour le frontend **Inertia v3 + React + TypeScript + Tailwind CSS v4**.

---

## 1. Principes Visuels Stricts
- **Zéro emoji :** Aucun emoji dans les boutons, titres, badges, menus ou alertes. Utiliser exclusivement **`lucide-react`** avec un trait uniforme (`strokeWidth={1.75}`).
- **Formatage monétaire :** Toujours afficher les montants en **FCFA** avec séparateur de milliers (ex. `12 500 FCFA`) et police à chiffres alignés (`tabular-nums`) dans tous les tableaux, tickets et compteurs.
- **Clarté avant l'esthétique :** Contraste élevé, hiérarchie visuelle immédiate et temps de réponse perçu instantané (états optimistes sur la caisse).

---

## 2. Deux Modes d'Interface Distincts

### A. Mode Terrain (Caisse / Serveur / Bar / Cuisine)
Conçu pour une utilisation **tactile (tablette / mobile / écran caisse)** dans un environnement sombre (bar la nuit) et rapide :
- **Thème :** **Mode sombre par défaut** (fond `#0B0F17`, surfaces/cartes `#141B29`, bordures `#232D42`, texte `#F8FAFC`).
- **Cibles tactiles :** Boutons produits et actions principales d'au moins **`48px` à `56px` de hauteur**.
- **Règle des 2 clics :** Sélectionner une table/comptoir -> toucher un produit -> envoyer au bar/cuisine en un minimum de gestes.
- **Bascule rapide par PIN :** Un bouton « Changer d'utilisateur » dans la barre supérieure ouvre un pavé numérique plein écran pour changer de serveur/caissier en 2 secondes sans déconnexion complète.
- **Indicateur réseau permanent :** Pastille visible en haut de l'écran (`En ligne` vert / `Hors-ligne — X commandes en attente` ambre).

### B. Mode Pilotage (Propriétaire / Gérant / Super Admin `/admin`)
Conçu pour l'analyse, la supervision multi-établissements et le contrôle anti-coulage (desktop et mobile) :
- **Thème :** Clair propre par défaut (fond `#F8FAFC`, cartes `#FFFFFF`, bordures `#E2E8F0`), avec bascule possible en mode sombre.
- **Densité maîtrisée :** Cartes KPI en haut de page (CA du jour, Écarts de caisse, Commandes en cours, Alertes actives), suivies de tableaux filtrables par établissement et par période.
- **Sélecteur d'établissement :** Pour le Propriétaire multi-bars, un sélecteur persistant dans la barre latérale permet de passer de **« Tous mes établissements »** à un bar précis.

---

## 3. Code Couleur Sémantique (Strict)
Utiliser ces couleurs de façon constante dans toute l'application :
- **Action principale / Marque :** Indigo / Bleu profond (`indigo-600` / `indigo-500`)
- **Succès / Payé / En ligne / Abonnement actif :** Émeraude (`emerald-600` / `emerald-500`)
- **Attention / En préparation / Période de grâce / Stock faible :** Ambre (`amber-500`)
- **Danger / Écart de caisse / Annulation / Abonnement expiré / Hors-ligne critique :** Rouge (`rose-600` / `rose-500`)
- **Neutre / Secondaire :** Slate (`slate-500` / `slate-400`)

---

## 4. Écrans Clés & Ergonomie Obligatoire

### 1. Écran Caisse Rapide (POS)
- **Layout 2 colonnes (tablette/desktop) :**
  - Gauche (65%) : Barre de catégories horizontale + grille de produits (nom, prix FCFA, pastille stock faible).
  - Droite (35%) : Ticket en cours (table sélectionnée, lignes avec `+ / -`, sous-total, gros bouton **Envoyer** et gros bouton **Encaisser**).
- **Modale d'encaissement :** Choix direct du mode enregistré (*Espèces, Airtel Money, Moov Money, Carte, Ardoise*) + bouton **Paiement mixte** permettant de répartir le total sur 2 modes.

### 2. Écran Clôture de Caisse à l'Aveugle
- **Règle d'affichage critique :** Tant que le caissier n'a pas cliqué sur **Valider la clôture**, l'interface **ne doit afficher aucun montant théorique** (ni le CA du shift, ni le total attendu).
- Champs numériques larges : *Espèces comptées*, *Total Airtel/Moov Money*, *Total Carte*, + champ *Commentaire*.
- Une fois validé : affichage du récapitulatif et enregistrement immédiat de l'écart (envoyé en temps réel au propriétaire si écart != 0).

### 3. Écran Bar / Cuisine (KDS Temps Réel via Reverb)
- Cartes de commandes triées par ancienneté avec chronomètre visible (passe en ambre > 10 min, rouge > 20 min).
- Un seul clic sur une carte fait avancer le statut : `En attente` -> `En préparation` -> `Prêt`.

### 4. Bandeau Abonnement & Lecture Seule
- En **période de grâce** : bandeau ambre discret en haut de l'interface du Propriétaire indiquant les jours restants.
- En **lecture seule** : bandeau rouge persistant expliquant l'expiration, avec tous les boutons d'action métier désactivés proprement.

---

## 5. Conventions Composants React / TypeScript
- Composants réutilisables organisés dans `resources/js/components/ui/` (boutons, modales, badges de statut, pavé numérique PIN, tableau de données).
- Formatage centralisé dans un helper unique `formatXaf(amount: number): string`.
- Aucune logique métier critique (calcul d'écart de caisse, validation PIN, vérification de plafond d'ardoise) uniquement côté client : le backend Laravel Rust fait toujours foi.