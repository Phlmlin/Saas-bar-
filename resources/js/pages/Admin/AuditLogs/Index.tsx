import { Head } from '@inertiajs/react';
import { ScrollText } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import type { Tone } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { statusLabels } from '@/lib/roles';
import type { OrganizationStatus } from '@/types';
import { billingCycleLabels, paymentMethodLabels } from '@/types/billing';
import type { BillingCycle, SubscriptionPaymentMethod } from '@/types/billing';

interface PlatformAuditEntry {
    id: number;
    admin: string | null;
    organization: string | null;
    action: string;
    payload: Record<string, unknown>;
    created_at: string;
}

const actionMeta: Record<string, { label: string; tone: Tone }> = {
    'organization.created': { label: 'Organisation créée', tone: 'primary' },
    'organization.status_changed': { label: 'Statut modifié', tone: 'warning' },
    'subscription.activated': { label: 'Paiement validé', tone: 'success' },
    'plan.created': { label: 'Forfait créé', tone: 'primary' },
    'plan.updated': { label: 'Forfait modifié', tone: 'neutral' },
};

function text(value: unknown, fallback = ''): string {
    return typeof value === 'string' ? value : fallback;
}

function summarize(entry: PlatformAuditEntry): string {
    const p = entry.payload;
    switch (entry.action) {
        case 'organization.created':
            return [text(p.name), text(p.owner_email)].filter(Boolean).join(' · ');
        case 'organization.status_changed': {
            const before = statusLabels[p.before as OrganizationStatus] ?? text(p.before, '—');
            const after = statusLabels[p.after as OrganizationStatus] ?? text(p.after, '—');
            const reason = text(p.reason);
            return reason ? `${before} → ${after} · ${reason}` : `${before} → ${after}`;
        }
        case 'subscription.activated': {
            const amount = typeof p.amount_xaf === 'number' ? formatXaf(p.amount_xaf) : '—';
            const method = paymentMethodLabels[p.payment_method as SubscriptionPaymentMethod] ?? text(p.payment_method);
            const cycle = billingCycleLabels[p.billing_cycle as BillingCycle]?.toLowerCase() ?? '';
            return [amount, method, cycle].filter(Boolean).join(' · ');
        }
        case 'plan.created':
            return `${text(p.name)} (${text(p.slug)})`;
        case 'plan.updated': {
            const after = p.after as Record<string, unknown> | undefined;
            if (!after) return 'Forfait mis à jour';
            const state = after.is_active ? 'actif' : 'inactif';
            return `${text(after.name)} · ${state}`;
        }
        default:
            return JSON.stringify(p);
    }
}

export default function AdminAuditLogsIndex({ entries }: { entries: PlatformAuditEntry[] }) {
    return (
        <>
            <Head title="Journal plateforme" />
            <PageHeader
                title="Journal plateforme"
                description="Historique en lecture seule des actions d'administration (ajout uniquement)."
            />
            {entries.length === 0 ? (
                <Card>
                    <EmptyState icon={ScrollText} title="Aucune entrée">
                        Les créations d'organisations, changements de statut, forfaits et paiements validés s'inscriront
                        ici.
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Date</Th>
                            <Th>Action</Th>
                            <Th>Administrateur</Th>
                            <Th>Organisation</Th>
                            <Th>Détails</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {entries.map((entry) => {
                            const meta = actionMeta[entry.action] ?? { label: entry.action, tone: 'neutral' as Tone };
                            return (
                                <Tr key={entry.id}>
                                    <Td className="whitespace-nowrap text-ink-muted tabular-nums">
                                        {formatDateTime(entry.created_at)}
                                    </Td>
                                    <Td>
                                        <Badge tone={meta.tone}>{meta.label}</Badge>
                                    </Td>
                                    <Td className="whitespace-nowrap">{entry.admin ?? '—'}</Td>
                                    <Td className="whitespace-nowrap">{entry.organization ?? '—'}</Td>
                                    <Td className="max-w-md text-ink-muted">{summarize(entry)}</Td>
                                </Tr>
                            );
                        })}
                    </tbody>
                </Table>
            )}
        </>
    );
}

AdminAuditLogsIndex.layout = (page: ReactNode) => <AdminLayout>{page}</AdminLayout>;
