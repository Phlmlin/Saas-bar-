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

export default function Error({ error }: Props) {
    const title = titles[error.status] ?? 'Une erreur est survenue';

    return (
        <div data-theme="pilotage" className="flex min-h-screen items-center justify-center bg-canvas px-6 text-ink">
            <Head title={title} />
            <main className="flex max-w-md flex-col items-start gap-4">
                <p className="text-sm font-medium text-primary tabular-nums">Erreur {error.status}</p>
                <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                <p className="text-sm text-ink-muted">{error.message}</p>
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
