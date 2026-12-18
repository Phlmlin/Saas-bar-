# Squelette de l'interface

Ce document décrit comment le frontend applique `docs/cadrage/design-system.md`.

## Espaces et routes

| Rôle | Après connexion | Layout |
| --- | --- | --- |
| `super_admin` | `/admin` | `AdminLayout` (clair) |
| `owner`, `manager` | `/dashboard` | `PilotageLayout` (clair) |
| `cashier`, `server`, `bar`, `kitchen` | `/terrain` | `TerrainLayout` (sombre) |

`GET /` aiguille selon le rôle (`home::show`, page `home` du framework) et envoie les invités vers
`/login`. La connexion compte les échecs par e-mail et IP (5 par minute) et refuse les comptes
désactivés. `DELETE /session` renvoie vers `/login` avec un message.

Le propriétaire choisit le site affiché (`PUT /current-establishment`, gardé en session, `404` sur
un site d'une autre organisation). Les rôles locaux restent sur leur site.

## Props partagées

`HandleInertiaRequests::share` fournit à chaque page `auth.user` (id, nom, e-mail, rôle) et
`tenant` : l'organisation (statut, jours de grâce restants), les établissements visibles
(`Establishment::visible_to`) et le site courant. Le menu de chaque rôle est décrit dans
`resources/js/lib/navigation.ts` ; il masque seulement ce qu'un rôle ne peut pas utiliser, le
serveur contrôle chaque route.

## États d'abonnement

- `grace_period` : bandeau ambre avec les jours restants.
- `read_only` : bandeau rouge persistant ; les boutons d'écriture se désactivent avec
  `useCanWrite()`, et le serveur refuse les écritures (`403`).
- `suspended` : toute page redirige vers `/subscription`, qui explique la suspension et garde la
  déconnexion.

## Design tokens

Les composants n'utilisent que des noms sémantiques (`bg-canvas`, `bg-surface`, `border-line`,
`text-ink`, `text-ink-muted`, `bg-primary`, `text-success-ink`, `bg-warning-soft`, `text-danger`...),
définis dans `resources/css/app.css`. Leurs valeurs changent selon l'attribut `data-theme` posé par
le layout : `pilotage` (clair) ou `terrain` (sombre, contrasté). Les hauteurs tactiles du terrain
sont `h-touch` (48 px) et `h-touch-lg` (56 px).

Règles : aucun emoji, icônes `lucide-react` via le composant `Icon` (trait 1,75), aucun dégradé,
montants via `formatXaf` dans un élément `tabular-nums`.

## Composants partagés

- `components/ui/` : `Button`, `Field`, `Card`, `Badge`, `Banner`, `PageHeader`, `EmptyState`,
  `Table`, `DetailList`, `Icon`, `BrandMark`.
- `components/navigation/` : `Sidebar`, `EstablishmentSwitcher`, `UserMenu`,
  `SubscriptionBanner`, `NetworkStatus`.
