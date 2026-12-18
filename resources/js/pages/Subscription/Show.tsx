import { Head, Link, usePage } from '@inertiajs/react';
import { LogOut } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Banner } from '@/components/ui/Banner';
import { Card } from '@/components/ui/Card';
import { DetailList } from '@/components/ui/DetailList';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDate } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { statusLabels, statusTones } from '@/lib/roles';
import type { OrganizationStatus } from '@/types';

interface Subscription {
    billing_cycle: 'monthly' | 'yearly';
    starts_at: string;
    ends_at: string;
    grace_ends_at: string;
    plan?: { name: string; price_monthly_xaf: number; price_yearly_xaf: number; max_establishments: number };
}

interface Props {
    organization_status: OrganizationStatus;
    subscription: Subscription | null;
}

export default function SubscriptionShow({ organization_status: status, subscription }: Props) {
    const isOwner = usePage().props.auth.user?.role === 'owner';
    const plan = subscription?.plan;

    return (
        <>
            <Head title="Abonnement" />
            <PageHeader title="Abonnement" actions={<Badge tone={statusTones[status]}>{statusLabels[status]}</Badge>} />

            {status === 'suspended' && (
                <Card className="flex flex-col gap-4 p-6">
                    <Banner tone="danger" title="Ce compte est suspendu">
                        L'accès aux établissements est bloqué.{' '}
                        {isOwner
                            ? 'Contactez Digital Green pour régulariser votre abonnement.'
                            : 'Rapprochez-vous du propriétaire de votre établissement.'}
                    </Banner>
                    <Link
                        href="/session"
                        method="delete"
                        as="button"
                        className="inline-flex h-10 items-center gap-2 self-start rounded-control border border-line-strong bg-surface px-4 text-sm font-medium hover:bg-surface-muted"
                    >
                        <Icon icon={LogOut} />
                        Se déconnecter
                    </Link>
                </Card>
            )}

            {isOwner && subscription && (
                <DetailList
                    items={[
                        { label: 'Formule', value: plan?.name },
                        {
                            label: 'Tarif',
                            value: plan && (
                                <span className="tabular-nums">
                                    {subscription.billing_cycle === 'yearly'
                                        ? `${formatXaf(plan.price_yearly_xaf)} par an`
                                        : `${formatXaf(plan.price_monthly_xaf)} par mois`}
                                </span>
                            ),
                        },
                        { label: 'Début', value: formatDate(subscription.starts_at) },
                        { label: 'Échéance', value: formatDate(subscription.ends_at) },
                        { label: 'Fin de la période de grâce', value: formatDate(subscription.grace_ends_at) },
                    ]}
                />
            )}

            {isOwner && !subscription && <Banner tone="neutral">Aucun abonnement enregistré pour le moment.</Banner>}
        </>
    );
}

SubscriptionShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
