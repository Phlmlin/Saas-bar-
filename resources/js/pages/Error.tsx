import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { Icon } from '@/components/ui/Icon';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const titles: Record<number, string> = {
    403: 'Accès refusé',
    404: 'Page introuvable',
    419: 'Page expirée',
    429: 'Trop de requêtes',
    500: 'Erreur du serveur',
    503: 'Service indisponible',
};

const defaultMessages: Record<number, string> = {
    401: 'Connectez-vous pour accéder à cette page.',
    403: "Vous n'avez pas les droits nécessaires pour accéder à cette page.",
    404: "Cette page n'existe pas ou a été déplacée.",
    419: 'Votre session a expiré. Rechargez la page puis réessayez.',
    429: 'Trop de requêtes envoyées. Patientez quelques instants avant de réessayer.',
    500: 'Une erreur interne est survenue. Veuillez réessayer.',
    503: 'Le service est temporairement indisponible.',
};

const englishDefaults = new Set([
    'Unauthorized',
    'Forbidden',
    'Not Found',
    'Page Expired',
    'Too Many Requests',
    'Server Error',
    'Internal Server Error',
    'Service Unavailable',
]);

export default function Error({ error }: Props) {
    const title = titles[error.status] ?? 'Une erreur est survenue';
    const message =
        !error.message || englishDefaults.has(error.message)
            ? (defaultMessages[error.status] ?? error.message)
            : error.message;

    return (
        <div data-theme="pilotage" className="flex min-h-screen items-center justify-center bg-canvas px-6 text-ink">
            <Head title={title} />
            <main className="flex max-w-md flex-col items-start gap-4">
                <p className="text-sm font-medium text-primary tabular-nums">Erreur {error.status}</p>
                <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                <p className="text-sm text-ink-muted">{message}</p>
                <Link
                    href="/"
                    className="mt-2 inline-flex items-center gap-2 text-sm font-medium text-primary hover:underline"
                >
                    <Icon icon={ArrowLeft} />
                    Retour à l'accueil
                </Link>
            </main>
        </div>
    );
}
