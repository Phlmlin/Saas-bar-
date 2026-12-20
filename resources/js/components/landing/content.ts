import type { LucideIcon } from 'lucide-react';
import {
    Boxes,
    Calculator,
    EyeOff,
    FileChartColumn,
    MapPinOff,
    NotebookPen,
    Receipt,
    RefreshCw,
    ShieldCheck,
    TrendingDown,
    WifiOff,
} from 'lucide-react';

/*
 * Every text of the public home page lives here so it can be edited in one place.
 * The contact details, prices, FAQ answers and legal notice are placeholders to replace
 * before going live.
 */

export const product = {
    name: 'Green',
    tagline: 'Gestion simple de bars, maquis et restaurants',
    publisher: 'Digital Green',
};

// TODO avant mise en production : remplacer le téléphone, le numéro WhatsApp, l'e-mail et la ville provisoires.
export const contact = {
    phone: '+241 77 12 34 56', // TODO: numéro provisoire
    whatsapp: '24177123456', // TODO: numéro WhatsApp provisoire, indicatif sans « + »
    email: 'contact@exemple.ga', // TODO: e-mail provisoire
    city: 'Libreville, Gabon', // TODO: à confirmer
};

export const demoHref = `https://wa.me/${contact.whatsapp}?text=${encodeURIComponent(
    `Bonjour, je souhaite une démonstration de ${product.name}.`,
)}`;

export const hero = {
    title: 'Gardez la main sur vos bars, même quand vous n’y êtes pas',
    lead: 'Une caisse rapide pour votre équipe au comptoir, et pour vous un suivi clair des recettes, des stocks et des manquants de chaque bar, directement depuis votre téléphone.',
};

export interface Point {
    icon: LucideIcon;
    title: string;
    text: string;
}

export const problems: Point[] = [
    {
        icon: TrendingDown,
        title: 'Des bouteilles qui disparaissent',
        text: 'Boissons offertes sans accord, casse non déclarée, verres trop remplis : le stock baisse sans que la caisse suive.',
    },
    {
        icon: Calculator,
        title: 'Des manquants le soir',
        text: 'À la fermeture, le compte ne tombe pas juste et personne ne sait dire quand ni pourquoi l’argent manque.',
    },
    {
        icon: MapPinOff,
        title: 'Aucune vue à distance',
        text: 'Dès que vous sortez du bar, vous devez attendre un appel ou un cahier papier pour savoir ce qui se vend.',
    },
];

export const features: Point[] = [
    {
        icon: Receipt,
        title: 'Caisse rapide et vente au verre',
        text: 'Prise de commande en quelques touches, paiement espèces, Airtel Money, Moov Money ou carte, à la bouteille comme au verre.',
    },
    {
        icon: EyeOff,
        title: 'Comptage libre à la fermeture',
        text: 'Le caissier compte ses billets sans voir la somme attendue. Green calcule le manquant ou le surplus et vous prévient aussitôt.',
    },
    {
        icon: ShieldCheck,
        title: 'Contrôle des pertes et vols',
        text: 'Toute annulation ou remise demande le code secret du gérant. Chaque geste sensible reste inscrit dans l’historique non modifiable.',
    },
    {
        icon: Boxes,
        title: 'Stocks et casiers suivis',
        text: 'Entrées par casier ou carton, pertes déclarées, comptage libre de la réserve et alerte « stock faible — à recommander ».',
    },
    {
        icon: NotebookPen,
        title: 'Carnets de crédit clients',
        text: 'Suivi clair des habitués avec plafond autorisé, remboursements enregistrés et blocage automatique si le plafond est dépassé.',
    },
    {
        icon: FileChartColumn,
        title: 'Bilans et export comptable',
        text: 'Recettes par jour, par moyen de paiement et par bar, meilleurs produits et export CSV prêt pour votre comptable.',
    },
];

export const multiSite = {
    title: 'Tous vos bars réunis dans un seul espace patron',
    text: 'Passez de « Tous mes bars » à un établissement précis en un geste. Recettes, services en cours et alertes remontent sur téléphone comme sur ordinateur.',
    points: [
        'Recettes du jour regroupées et détaillées par bar',
        'Services ouverts et manquants ou surplus à la fermeture',
        'Alertes stock faible et dépassement de crédit en direct',
        'Équipe avec des droits limités à son propre établissement',
    ],
};

export const offline = {
    title: 'La salle continue même si le réseau coupe',
    text: 'Pendant une coupure internet, seule l’ouverture de nouvelles commandes fonctionne hors ligne : elles sont gardées sur l’appareil et envoyées une seule fois au retour du réseau. Les encaissements, les tournées ajoutées et les corrections attendent le retour de la connexion.',
    steps: [
        {
            icon: WifiOff,
            title: 'Coupure signalée',
            text: 'Un voyant clair prévient le serveur et le caissier que l’appareil travaille hors ligne.',
        },
        {
            icon: Receipt,
            title: 'Nouvelles commandes gardées',
            text: 'Les tickets créés restent en sécurité sur l’appareil. Encaissements et corrections attendent le réseau.',
        },
        {
            icon: RefreshCw,
            title: 'Envoi automatique',
            text: 'Dès que la connexion revient, tout est transmis au serveur sans créer de doublon.',
        },
    ],
};

export interface Plan {
    name: string;
    priceMonthlyXaf: number;
    priceYearlyXaf: number;
    audience: string;
    features: string[];
    highlighted?: boolean;
}

// TODO avant mise en production : tarifs provisoires (repris du jeu de démo), à aligner sur la table plans.
export const plans: Plan[] = [
    {
        name: 'Solo',
        priceMonthlyXaf: 15_000, // TODO: tarif provisoire
        priceYearlyXaf: 150_000, // TODO: tarif provisoire
        audience: 'Pour un bar, un snack ou un maquis',
        features: [
            '1 établissement',
            'Caisse, tables et stocks par casier',
            'Comptage libre à la fermeture',
            'Carnets de crédit clients',
        ],
    },
    {
        name: 'Multi-Bars',
        priceMonthlyXaf: 35_000, // TODO: tarif provisoire
        priceYearlyXaf: 350_000, // TODO: tarif provisoire
        audience: 'Pour gérer plusieurs établissements',
        features: [
            'Jusqu’à 3 établissements',
            'Tout le forfait Solo',
            'Espace patron consolidé',
            'Bilans et export CSV',
        ],
        highlighted: true,
    },
    {
        name: 'Groupe',
        priceMonthlyXaf: 75_000, // TODO: tarif provisoire
        priceYearlyXaf: 750_000, // TODO: tarif provisoire
        audience: 'Pour les réseaux et grandes enseignes',
        features: [
            'Jusqu’à 10 établissements',
            'Tout le forfait Multi-Bars',
            'Accompagnement au démarrage',
            'Support prioritaire',
        ],
    },
];

export const billing = {
    trial: 'Essai gratuit de 14 jours, sans engagement.', // TODO: durée d'essai provisoire
    methods: 'Abonnement réglé par Airtel Money, Moov Money, virement bancaire ou espèces.',
};

export const faq = [
    {
        question: 'Mes données sont-elles bien séparées des autres bars ?',
        answer: 'Oui. Chaque entreprise est strictement isolée dans la base de données : personne ne peut lire les chiffres d’un autre client. Les mots de passe et codes secrets ne sont jamais enregistrés en clair.',
    },
    {
        question: 'Quel matériel faut-il acheter ?',
        answer: 'Un téléphone Android, une tablette ou un ordinateur avec un navigateur récent suffit. Rien de lourd à installer.',
    },
    {
        question: 'Comment démarre-t-on concrètement ?',
        answer: 'Nous créons votre compte, vous renseignez votre carte, vos prix en FCFA et vos casiers en stock, puis nous formons l’équipe. Comptez une journée pour un bar.',
    },
    {
        question: 'Que se passe-t-il quand internet coupe en plein service ?',
        answer: 'Seule l’ouverture de nouvelles commandes fonctionne sans réseau : elles sont gardées sur l’appareil puis envoyées une seule fois au retour de la connexion. Les encaissements, les tournées ajoutées à une commande et les corrections attendent le retour du réseau.',
    },
    {
        question: 'Les clients paient-ils dans l’application ?',
        answer: 'Non. Ils paient sur place comme d’habitude (espèces, Airtel Money, Moov Money, carte ou crédit client) ; la caisse enregistre seulement le moyen utilisé pour que vos comptes tombent juste.',
    },
    {
        question: 'Et si je tarde à renouveler mon abonnement ?',
        answer: 'Vous bénéficiez de trois jours de grâce, puis le compte passe en lecture seule : vos données restent consultables et rien n’est perdu.',
    },
];

// TODO avant mise en production : mentions légales provisoires (RCCM, NIF, hébergeur).
export const legal = {
    publisher: 'Green est édité par Digital Green, Libreville, Gabon.',
    registration: 'RCCM : à compléter. NIF : à compléter.',
    hosting: 'Hébergement : à compléter.',
};
