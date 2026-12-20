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
            <Head title="Fermetures de caisse" />
            <PageHeader
                title="Fermetures de caisse"
                description={`Services et fermetures de caisse de ${establishment.name}, du plus récent au plus ancien.`}
            />
            {closings.length === 0 ? (
                <Card>
                    <EmptyState icon={Banknote} title="Aucun service enregistré">
                        Les caisses ouvertes et fermées depuis l'espace bar & salle apparaîtront ici.
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th className="px-2.5 lg:px-3">Ouverture</Th>
                            <Th className="px-2.5 lg:px-3">Caissier</Th>
                            <Th className="px-2.5 text-right whitespace-nowrap lg:px-3">Départ</Th>
                            <Th className="px-2.5 text-right whitespace-nowrap lg:px-3">Compté</Th>
                            <Th className="px-2.5 text-right whitespace-nowrap lg:px-3">Attendu</Th>
                            <Th className="px-2.5 text-right whitespace-nowrap lg:px-3">Manquant / surplus</Th>
                            <Th className="px-2.5 lg:px-3">Clôture</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {closings.map((closing) => (
                            <Tr key={closing.id}>
                                <Td className="px-2.5 whitespace-nowrap tabular-nums lg:px-3">
                                    {formatDateTime(closing.opened_at)}
                                </Td>
                                <Td className="px-2.5 lg:px-3">{closing.opened_by ?? '—'}</Td>
                                <Td className="px-2.5 text-right whitespace-nowrap tabular-nums lg:px-3">
                                    {formatXaf(closing.opening_float_xaf)}
                                </Td>
                                <Td className="px-2.5 text-right whitespace-nowrap tabular-nums lg:px-3">
                                    {amount(closing.declared_total_xaf)}
                                </Td>
                                <Td className="px-2.5 text-right whitespace-nowrap tabular-nums lg:px-3">
                                    {amount(closing.expected_total_xaf)}
                                </Td>
                                <Td className="px-2.5 text-right whitespace-nowrap tabular-nums lg:px-3">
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
                                <Td className="px-2.5 whitespace-nowrap tabular-nums lg:px-3">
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
