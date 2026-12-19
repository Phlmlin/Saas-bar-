import { Head, Link } from '@inertiajs/react';
import { Banknote } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import type { CatalogEstablishment } from '@/types/catalog';
import type { Closing } from '@/types/shifts';
import { discrepancyLabel, discrepancyTone, formatDiscrepancy } from '@/types/shifts';

interface Props {
    establishment: CatalogEstablishment;
    closings: Closing[];
}

export default function ShiftsIndex({ establishment, closings }: Props) {
    return (
        <>
            <Head title="Clôtures de caisse" />
            <PageHeader
                title="Clôtures de caisse"
                description={`Sessions de caisse de ${establishment.name}, de la plus récente à la plus ancienne.`}
            />
            {closings.length === 0 ? (
                <Card>
                    <EmptyState icon={Banknote} title="Aucune session de caisse">
                        Les caisses ouvertes et clôturées depuis l'écran terrain apparaîtront ici.
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Ouverture</Th>
                            <Th>Caissier</Th>
                            <Th className="text-right">Fond de caisse</Th>
                            <Th className="text-right">Compté</Th>
                            <Th className="text-right">Attendu</Th>
                            <Th className="text-right">Écart</Th>
                            <Th>Clôture</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {closings.map((closing) => (
                            <Tr key={closing.id}>
                                <Td className="whitespace-nowrap tabular-nums">{formatDateTime(closing.opened_at)}</Td>
                                <Td>{closing.opened_by ?? '—'}</Td>
                                <Td className="text-right tabular-nums">{formatXaf(closing.opening_float_xaf)}</Td>
                                <Td className="text-right tabular-nums">{amount(closing.declared_total_xaf)}</Td>
                                <Td className="text-right tabular-nums">{amount(closing.expected_total_xaf)}</Td>
                                <Td className="text-right tabular-nums">
                                    {closing.discrepancy_xaf === null ? (
                                        '—'
                                    ) : (
                                        <Link
                                            href={`/shifts/${closing.id}`}
                                            className="inline-flex flex-col items-end gap-1 hover:underline"
                                        >
                                            {formatDiscrepancy(closing.discrepancy_xaf)}
                                            <Badge tone={discrepancyTone(closing.discrepancy_xaf)}>
                                                {discrepancyLabel(closing.discrepancy_xaf)}
                                            </Badge>
                                        </Link>
                                    )}
                                </Td>
                                <Td className="whitespace-nowrap tabular-nums">
                                    {closing.closed_at ? (
                                        formatDateTime(closing.closed_at)
                                    ) : (
                                        <Badge tone="primary">Caisse ouverte</Badge>
                                    )}
                                </Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}
        </>
    );
}

function amount(value: number | null): string {
    return value === null ? '—' : formatXaf(value);
}

ShiftsIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
