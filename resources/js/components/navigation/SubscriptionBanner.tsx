import { Link, usePage } from '@inertiajs/react';

import { Banner } from '@/components/ui/Banner';

/**
 * Grace period: a discreet amber notice with the days left. Read-only: a persistent red
 * notice explaining why actions are disabled.
 */
export function SubscriptionBanner() {
    const { auth, tenant } = usePage().props;
    const organization = tenant?.organization;
    const isOwner = auth.user?.role === 'owner';

    if (organization?.status === 'grace_period') {
        const days = organization.grace_days_left ?? 0;
        return (
            <Banner tone="warning" title="Abonnement arrivé à échéance" action={isOwner && <SubscriptionLink />}>
                {days > 1
                    ? `Il reste ${days} jours avant le passage en lecture seule.`
                    : 'Le compte passera en lecture seule dans moins de 24 heures.'}
            </Banner>
        );
    }

    if (organization?.status === 'read_only') {
        return (
            <Banner tone="danger" title="Compte en lecture seule" action={isOwner && <SubscriptionLink />}>
                L'abonnement a expiré. Les données restent consultables, mais aucune opération ne peut être enregistrée
                tant que l'abonnement n'est pas renouvelé.
            </Banner>
        );
    }

    return null;
}

function SubscriptionLink() {
    return (
        <Link href="/subscription" className="shrink-0 text-sm font-medium text-primary hover:underline">
            Voir l'abonnement
        </Link>
    );
}
