# Glossaire terrain — Green (Gabon / FCFA)

Ce glossaire définit le vocabulaire affiché aux utilisateurs dans l'interface (`resources/js/`), sans modifier les noms de tables, colonnes, routes ni identifiants techniques du code ou de l'API.

| Terme technique / à éviter | Terme affiché dans l'interface | Remarques |
|---|---|---|
| anti-coulage | **contrôle des pertes et vols** / **suivi des pertes et manquants** | Plus direct pour les patrons et gérants de maquis/bars |
| clôture à l'aveugle | **comptage libre à la fermeture** | Le caissier compte ce qu'il a avant de voir l'attendu |
| journal d'audit / journal anti-coulage | **historique des actions sensibles** | Trace non modifiable des annulations, codes refusés, manquants |
| écart de caisse | **manquant / surplus** | Explicite selon le signe (`Manquant` en rouge brique, `Surplus` en vert) |
| fond de caisse | **monnaie de départ** | Billets et pièces mis dans la caisse à l'ouverture |
| session / shift | **service en cours** / **ouverture de caisse** | Langage naturel du bar |
| ardoise | **crédit client** / **carnet de crédit** | Compréhensible partout au Gabon et en Afrique centrale |
| SKU | **code produit** | Libellé lisible dans les formulaires catalogue |
| pack_size / pack | **casier / carton** | Unité courante d'achat des boissons |
| POS | **caisse** | Jamais d'acronyme anglais dans l'UI |
| KDS | **écran bar / cuisine** | Jamais d'acronyme anglais dans l'UI |
| mode terrain / pilotage | **espace bar & salle** / **espace patron** | Noms clairs pour les deux univers |
| organisation / tenant (hors `/admin`) | **entreprise** / **mes bars** | Sur `/admin`, « organisation » reste accepté pour la vue plateforme |
| PIN gérant / code PIN | **code secret du gérant** | 4 à 6 chiffres, jamais affiché en clair |
| seuil d'alerte | **stock faible — à recommander** | Actionnable immédiatement |

## Règles éditoriales
- Montants toujours en **FCFA** entiers, alignés avec `tabular-nums` via `formatXaf`.
- Aucun emoji dans l'interface : icônes vectorielles `lucide-react` uniquement (`strokeWidth={1.75}`).
- Ton chaleureux, simple et concret, sans jargon SaaS inutile.
- Sur le hors-ligne, toujours préciser honnêtement que **seule l'ouverture de nouvelles commandes** fonctionne sans réseau ; les encaissements, tournées ajoutées et corrections attendent le retour du réseau.
