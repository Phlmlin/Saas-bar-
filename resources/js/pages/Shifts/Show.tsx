import { Head } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { Badge } from '@/components/ui/Badge';
import { ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import { cx } from '@/components/ui/cx';
import PilotageLayout from '@/layouts/PilotageLayout';
import TerrainLayout from '@/layouts/TerrainLayout';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import type { ShiftRecap } from '@/types/shifts';
import { discrepancyLabel, discrepancyTone, formatDiscrepancy } from '@/types/shifts';

interface Props {
    shift: ShiftRecap;
    establishment_id: number;
    /** The owner and the manager come from the closings list; the cashier from the floor. */
    reviews: boolean;
}

export default function ShiftShow({ shift, establishment_id, reviews }: Props) {
    const rows = [
        { label: 'Espèces', declared: shift.declared_cash_xaf, expected: shift.expected_cash_xaf },
        {
            label: 'Airtel Money et Moov Money',
            declared: shift.declared_mobile_money_xaf,
            expected: shift.expected_mobile_money_xaf,
        },
        { label: 'Carte bancaire', declared: shift.declared_card_xaf, expected: shift.expected_card_xaf },
    ];
    const declared = rows.reduce((total, row) => total + row.declared, 0);
    const expected = rows.reduce((total, row) => total + row.expected, 0);
    const tone = discrepancyTone(shift.discrepancy_xaf);
    // The owner and the manager read the recap in their own space, the cashier stays on the floor.
    const Layout = reviews ? PilotageLayout : TerrainLayout;

    return (
        <Layout>
            <Head title="Récapitulatif de clôture" />
            <div className="flex flex-col gap-1">
                <ButtonLink
                    href={reviews ? `/establishments/${establishment_id}/shifts` : '/terrain'}
                    variant="ghost"
                    size="sm"
                    icon={ArrowLeft}
                    className="self-start"
                >
                    {reviews ? 'Clôtures' : 'Retour'}
                </ButtonLink>
                <h1 className="text-xl font-semibold">Récapitulatif de clôture</h1>
                <p className="text-sm text-ink-muted">
                    Caisse {shift.opened_by && `de ${shift.opened_by}, `}ouverte le {formatDateTime(shift.opened_at)},
                    clôturée le {formatDateTime(shift.closed_at)}. Monnaie de départ :{' '}
                    <span className="tabular-nums">{formatXaf(shift.opening_float_xaf)}</span>.
                </p>
            </div>
            <Card
                className={cx(
                    'flex flex-wrap items-center justify-between gap-3 border-2 p-5',
                    tone === 'danger' ? 'border-danger/50' : 'border-success/50',
                )}
            >
                <div className="flex flex-col gap-1">
                    <span className="text-sm text-ink-muted">Écart</span>
                    <span
                        className={cx(
                            'text-3xl font-semibold tabular-nums',
                            tone === 'danger' ? 'text-danger-ink' : 'text-success-ink',
                        )}
                    >
                        {formatDiscrepancy(shift.discrepancy_xaf)}
                    </span>
                </div>
                <Badge tone={tone}>{discrepancyLabel(shift.discrepancy_xaf)}</Badge>
            </Card>
            <Table>
                <thead>
                    <tr>
                        <Th>Moyen de paiement</Th>
                        <Th className="text-right">Compté</Th>
                        <Th className="text-right">Attendu</Th>
                        <Th className="text-right">Écart</Th>
                    </tr>
                </thead>
                <tbody>
                    {rows.map((row) => (
                        <Tr key={row.label}>
                            <Td>{row.label}</Td>
                            <Td className="text-right tabular-nums">{formatXaf(row.declared)}</Td>
                            <Td className="text-right tabular-nums">{formatXaf(row.expected)}</Td>
                            <Td className="text-right tabular-nums">
                                {formatDiscrepancy(row.declared - row.expected)}
                            </Td>
                        </Tr>
                    ))}
                    <Tr>
                        <Td className="font-semibold">Total</Td>
                        <Td className="text-right font-semibold tabular-nums">{formatXaf(declared)}</Td>
                        <Td className="text-right font-semibold tabular-nums">{formatXaf(expected)}</Td>
                        <Td className="text-right font-semibold tabular-nums">
                            {formatDiscrepancy(shift.discrepancy_xaf)}
                        </Td>
                    </Tr>
                </tbody>
            </Table>
            {shift.closing_note && (
                <Card className="p-5">
                    <p className="text-sm text-ink-muted">Commentaire</p>
                    <p className="mt-1 text-sm whitespace-pre-line text-ink">{shift.closing_note}</p>
                </Card>
            )}
        </Layout>
    );
}
