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
    tagline: 'Gestion de bars et restaurants',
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
    title: 'Pilotez vos bars et restaurants à distance, sans coulage',
    lead: 'Une caisse rapide pour vos équipes, et pour vous un suivi en temps réel des ventes, de la caisse et des stocks de chaque établissement, où que vous soyez.',
};

export interface Point {
    icon: LucideIcon;
    title: string;
    text: string;
}

export const problems: Point[] = [
    {
        icon: TrendingDown,
        title: 'Des pertes invisibles',
        text: 'Bouteilles offertes, verres mal servis, casse non déclarée : le stock fond sans que personne ne sache pourquoi.',
    },
    {
        icon: Calculator,
        title: 'Des écarts de caisse',
        text: 'Le soir, le compte ne tombe pas juste et il est impossible de savoir à quel moment la différence est apparue.',
    },
    {
        icon: MapPinOff,
        title: 'Aucun suivi à distance',
        text: 'Dès que vous quittez l’établissement, vous ne voyez plus ce qui se vend, ni qui encaisse quoi.',
    },
];

export const features: Point[] = [
    {
        icon: Receipt,
        title: 'Caisse rapide et vente au verre',
        text: 'Commandes en quelques touches, paiement espèces, Airtel Money, Moov Money ou carte, et vente à la bouteille ou au verre.',
    },
    {
        icon: EyeOff,
        title: 'Clôture de caisse à l’aveugle',
        text: 'Le caissier compte sans voir le montant attendu. L’écart est calculé par le serveur et vous est remonté.',
    },
    {
        icon: ShieldCheck,
        title: 'Anti-coulage',
        text: 'Annulations et remises validées par le PIN du gérant, et chaque action sensible inscrite dans un journal non modifiable.',
    },
    {
        icon: Boxes,
        title: 'Stocks et alertes de seuil',
        text: 'Entrées par casier, pertes, inventaire à l’aveugle, et une alerte dès qu’un produit passe sous son seuil.',
    },
    {
        icon: NotebookPen,
        title: 'Ardoises clients',
        text: 'Crédit client avec plafond, remboursements tracés et solde toujours à jour pour chaque habitué.',
    },
    {
        icon: FileChartColumn,
        title: 'Bilans et export',
        text: 'Chiffre d’affaires par jour, par moyen de paiement et par établissement, exportable en CSV pour votre comptable.',
    },
];

export const multiSite = {
    title: 'Tous vos établissements sur un seul écran',
    text: 'Passez de « Tous mes établissements » à un bar précis en un geste. Ventes, caisses ouvertes et alertes arrivent en direct, depuis votre téléphone comme depuis un ordinateur.',
    points: [
        'Chiffre d’affaires du jour consolidé et par site',
        'Caisses ouvertes et écarts de clôture',
        'Alertes de stock et d’ardoise en temps réel',
        'Gérants et employés avec des droits limités à leur site',
    ],
};

export const offline = {
    title: 'Ça marche même sans réseau',
    text: 'Pendant une coupure internet, la caisse continue d’ouvrir les commandes : elles sont gardées sur l’appareil et envoyées automatiquement dès le retour du réseau, sans doublon. Les encaissements, les tournées ajoutées et les corrections, eux, attendent le retour du réseau.',
    steps: [
        {
            icon: WifiOff,
            title: 'Coupure détectée',
            text: 'Un indicateur prévient l’équipe que la caisse travaille hors ligne.',
        },
        {
            icon: Receipt,
            title: 'Commandes gardées',
            text: 'Les nouvelles commandes sont enregistrées sur l’appareil. Encaissements et corrections attendent le réseau.',
        },
        {
            icon: RefreshCw,
            title: 'Synchronisation',
            text: 'Tout repart au serveur au retour du réseau, une seule fois.',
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
        audience: 'Pour un bar ou un maquis',
        features: ['1 établissement', 'Caisse, tables et stocks', 'Clôture à l’aveugle', 'Ardoises clients'],
    },
    {
        name: 'Multi-Bars',
        priceMonthlyXaf: 35_000, // TODO: tarif provisoire
        priceYearlyXaf: 350_000, // TODO: tarif provisoire
        audience: 'Pour un propriétaire de plusieurs sites',
        features: [
            'Jusqu’à 3 établissements',
            'Tout le forfait Solo',
            'Tableau de bord consolidé',
            'Bilans et export CSV',
        ],
        highlighted: true,
    },
    {
        name: 'Groupe',
        priceMonthlyXaf: 75_000, // TODO: tarif provisoire
        priceYearlyXaf: 750_000, // TODO: tarif provisoire
        audience: 'Pour les groupes et les franchises',
        features: [
            'Jusqu’à 10 établissements',
            'Tout le forfait Multi-Bars',
            'Accompagnement à la mise en route',
            'Support prioritaire',
        ],
    },
];

export const billing = {
    trial: 'Essai gratuit de 14 jours, sans engagement.', // TODO: durée d'essai provisoire
    methods: 'Abonnement réglé par Airtel Money, Moov Money ou virement bancaire.',
};

export const faq = [
    {
        question: 'Mes données sont-elles en sécurité ?',
        answer: 'Chaque organisation est isolée au niveau de la base de données : un établissement ne peut jamais lire les données d’un autre. Les mots de passe et les PIN ne sont jamais stockés en clair, et les actions sensibles sont journalisées.',
    },
    {
        question: 'De quel matériel ai-je besoin ?',
        answer: 'Un téléphone Android, une tablette ou un ordinateur avec un navigateur récent suffit. Aucune installation de logiciel n’est nécessaire.',
    },
    {
        question: 'Comment se passe la mise en route ?',
        answer: 'Nous créons votre compte, vous saisissez votre carte et vos stocks de départ, puis nous formons vos équipes. Comptez une journée pour un établissement.',
    },
    {
        question: 'Que se passe-t-il pendant une coupure internet ?',
        answer: 'Seule l’ouverture de nouvelles commandes fonctionne sans réseau : elles sont gardées sur l’appareil puis envoyées une seule fois au retour de la connexion. Les encaissements, les tournées ajoutées à une commande et les corrections (annulations, remises) attendent le retour du réseau.',
    },
    {
        question: 'Mes clients peuvent-ils payer en ligne ?',
        answer: 'Non. Vos clients paient sur place comme d’habitude ; la caisse enregistre seulement le moyen utilisé pour que vos comptes soient justes.',
    },
    {
        question: 'Que se passe-t-il si je ne renouvelle pas mon abonnement ?',
        answer: 'Vous gardez trois jours de grâce, puis le compte passe en lecture seule : vos données restent consultables et rien n’est supprimé.',
    },
];

// TODO avant mise en production : mentions légales provisoires (RCCM, NIF, hébergeur).
export const legal = {
    publisher: 'Green est édité par Digital Green, Libreville, Gabon.',
    registration: 'RCCM : à compléter. NIF : à compléter.',
    hosting: 'Hébergement : à compléter.',
};
