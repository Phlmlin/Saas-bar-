import { Head, router } from '@inertiajs/react';
import { ShieldAlert } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import type { JournalEntry } from '@/types/audit';
import { auditActions } from '@/types/audit';
import type { CatalogEstablishment } from '@/types/catalog';

interface Props {
    entries: JournalEntry[];
    establishments: CatalogEstablishment[];
    selected_establishment_id: number | null;
}

/** The anti-theft journal, read-only: nothing in it can be edited or removed. */
export default function AuditLogsIndex({ entries, establishments, selected_establishment_id }: Props) {
    return (
        <>
            <Head title="Historique des actions sensibles" />
            <PageHeader
                title="Historique des actions sensibles"
                description="Annulations, remises, tickets supprimés, manquants ou surplus et codes secrets refusés, du plus récent au plus ancien. Cet historique ne peut être ni modifié ni effacé."
            />
            {establishments.length > 1 && (
                <label className="flex max-w-xs flex-col gap-1.5 text-sm font-medium">
                    Établissement
                    <select
                        value={selected_establishment_id ?? ''}
                        onChange={(event) =>
                            router.get('/audit-logs', event.target.value ? { establishment: event.target.value } : {})
                        }
                        className="h-10 rounded-control border border-line-strong bg-surface px-3 font-normal text-ink"
                    >
                        <option value="">Tous les établissements</option>
                        {establishments.map((site) => (
                            <option key={site.id} value={site.id}>
                                {site.name}
                            </option>
                        ))}
                    </select>
                </label>
            )}
            {entries.length === 0 ? (
                <Card>
                    <EmptyState icon={ShieldAlert} title="Aucun événement">
                        Les annulations, remises et manquants ou surplus s'inscriront ici automatiquement.
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Date</Th>
                            <Th>Événement</Th>
                            <Th>Établissement</Th>
                            <Th>Par</Th>
                            <Th>Validé par</Th>
                            <Th className="text-right">Montant</Th>
                            <Th>Motif</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {entries.map((entry) => {
                            const action = auditActions[entry.action] ?? { label: entry.action, tone: 'neutral' };
                            return (
                                <Tr key={entry.id}>
                                    <Td className="whitespace-nowrap tabular-nums">
                                        {formatDateTime(entry.created_at)}
                                    </Td>
                                    <Td>
                                        <Badge tone={action.tone}>{action.label}</Badge>
                                    </Td>
                                    <Td>{entry.establishment ?? '—'}</Td>
                                    <Td>{entry.user ?? '—'}</Td>
                                    <Td>{entry.approved_by ?? '—'}</Td>
                                    <Td className="text-right whitespace-nowrap tabular-nums">
                                        {entry.amount_xaf === null ? '—' : formatXaf(entry.amount_xaf)}
                                    </Td>
                                    <Td className="max-w-xs">
                                        {entry.action === 'pin.refused' && entry.reason
                                            ? `Tentative : ${(auditActions[entry.reason]?.label ?? entry.reason).toLowerCase()}`
                                            : (entry.reason ?? '—')}
                                    </Td>
                                </Tr>
                            );
                        })}
                    </tbody>
                </Table>
            )}
        </>
    );
}

AuditLogsIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
