import { Head, router } from '@inertiajs/react';
import { Download, HandCoins, NotebookPen, Scale, TrendingUp, Wallet } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useState } from 'react';
import type { FormEvent, ReactNode } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDate, formatDay } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { formatDiscrepancy } from '@/types/shifts';

interface Line {
    label: string;
    tickets: number;
    cash_xaf: number;
    mobile_money_xaf: number;
    card_xaf: number;
    tab_xaf: number;
    repayments_xaf: number;
    discounts_xaf: number;
    discrepancy_xaf: number;
    closings: number;
    sales_xaf: number;
    received_xaf: number;
}

interface TopProduct {
    name: string;
    quantity: number;
    revenue_xaf: number;
}

interface Props {
    from: string;
    to: string;
    /** Today in Gabon, for the quick periods. */
    today: string;
    site: string | null;
    days: Line[];
    sites: Line[];
    totals: Line;
    top_products: TopProduct[];
    max_days: number;
}

/** Shifts a `YYYY-MM-DD` day by whole days, in UTC so no time zone moves it. */
function shift(isoDate: string, days: number): string {
    const date = new Date(`${isoDate}T00:00:00Z`);
    date.setUTCDate(date.getUTCDate() + days);
    return date.toISOString().slice(0, 10);
}

/**
 * The financial report over a period. Every figure comes from the server, summed from the tills'
 * records; the page only lays them out and links the CSV export of the same period.
 */
export default function ReportsShow({ from, to, today, site, days, sites, totals, top_products, max_days }: Props) {
    const [range, setRange] = useState({ from, to });
    const query = new URLSearchParams({ from, to }).toString();

    function show(event: FormEvent) {
        event.preventDefault();
        router.get('/reports', range, { preserveState: false });
    }

    function preset(start: string, end: string) {
        router.get('/reports', { from: start, to: end });
    }

    return (
        <>
            <Head title="Bilans" />
            <PageHeader
                title="Bilans financiers"
                description={`${site ?? 'Tous mes établissements'} · du ${formatDate(from)} au ${formatDate(to)}`}
                actions={
                    <a
                        href={`/report-export?${query}`}
                        className="inline-flex h-10 items-center justify-center gap-2 rounded-control border border-line-strong bg-surface px-4 text-sm font-medium text-ink hover:bg-surface-muted"
                    >
                        <Icon icon={Download} />
                        Exporter en CSV
                    </a>
                }
            />

            <Card className="flex flex-wrap items-end gap-4 p-4">
                <form onSubmit={show} className="flex flex-wrap items-end gap-3">
                    <DateInput
                        label="Du"
                        value={range.from}
                        max={range.to}
                        onChange={(value) => setRange({ ...range, from: value })}
                    />
                    <DateInput
                        label="Au"
                        value={range.to}
                        min={range.from}
                        onChange={(value) => setRange({ ...range, to: value })}
                    />
                    <Button type="submit">Afficher</Button>
                </form>
                <div className="flex flex-wrap gap-2">
                    <Button variant="ghost" size="sm" onClick={() => preset(today, today)}>
                        Aujourd'hui
                    </Button>
                    <Button variant="ghost" size="sm" onClick={() => preset(shift(today, -6), today)}>
                        7 derniers jours
                    </Button>
                    <Button variant="ghost" size="sm" onClick={() => preset(`${today.slice(0, 8)}01`, today)}>
                        Ce mois-ci
                    </Button>
                </div>
                <p className="w-full text-xs text-ink-subtle">
                    Période de {max_days} jours au plus, jours en heure du Gabon.
                </p>
            </Card>

            <section aria-label="Totaux de la période" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <Total
                    label="Ventes"
                    icon={TrendingUp}
                    hint={`${totals.tickets} ticket${totals.tickets > 1 ? 's' : ''} encaissé${totals.tickets > 1 ? 's' : ''}, crédits clients compris`}
                >
                    {formatXaf(totals.sales_xaf)}
                </Total>
                <Total label="Encaissé" icon={Wallet} hint="Espèces, mobile money, carte et remboursements de crédit">
                    {formatXaf(totals.received_xaf)}
                </Total>
                <Total
                    label="Mis à crédit"
                    icon={NotebookPen}
                    hint={`${formatXaf(totals.repayments_xaf)} remboursés sur la période`}
                >
                    {formatXaf(totals.tab_xaf)}
                </Total>
                <Total
                    label="Manquants / surplus"
                    icon={Scale}
                    hint={`${totals.closings} clôture${totals.closings > 1 ? 's' : ''}, remises ${formatXaf(totals.discounts_xaf)}`}
                    tone={totals.discrepancy_xaf === 0 ? undefined : 'danger'}
                >
                    {totals.closings === 0 ? '—' : formatDiscrepancy(totals.discrepancy_xaf)}
                </Total>
            </section>

            {sites.length > 1 && (
                <section className="flex flex-col gap-3">
                    <h2 className="text-base font-semibold text-ink">Par établissement</h2>
                    <LinesTable lines={sites} totals={totals} first="Établissement" label={(line) => line.label} />
                </section>
            )}

            <section className="flex flex-col gap-3">
                <h2 className="text-base font-semibold text-ink">Top produits</h2>
                {top_products.length === 0 ? (
                    <Card>
                        <EmptyState icon={HandCoins} title="Aucun produit vendu">
                            Aucun article encaissé sur cette période.
                        </EmptyState>
                    </Card>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>Produit</Th>
                                <Th className="text-right whitespace-nowrap">Quantité vendue</Th>
                                <Th className="text-right whitespace-nowrap">Chiffre d'affaires</Th>
                            </tr>
                        </thead>
                        <tbody>
                            {top_products.map((product) => (
                                <Tr key={product.name}>
                                    <Td className="font-medium">{product.name}</Td>
                                    <Td className="text-right whitespace-nowrap tabular-nums">{product.quantity}</Td>
                                    <Td className="text-right whitespace-nowrap tabular-nums">
                                        {formatXaf(product.revenue_xaf)}
                                    </Td>
                                </Tr>
                            ))}
                        </tbody>
                    </Table>
                )}
            </section>

            <section className="flex flex-col gap-3">
                <h2 className="text-base font-semibold text-ink">Par jour</h2>
                {days.length === 0 ? (
                    <Card>
                        <EmptyState icon={HandCoins} title="Aucune activité">
                            Aucun encaissement ni aucune clôture sur cette période.
                        </EmptyState>
                    </Card>
                ) : (
                    <LinesTable lines={days} totals={totals} first="Jour" label={(line) => formatDay(line.label)} />
                )}
            </section>
        </>
    );
}

function LinesTable({
    lines,
    totals,
    first,
    label,
}: {
    lines: Line[];
    totals: Line;
    first: string;
    label: (line: Line) => string;
}) {
    const columns: { title: string; className?: string; value: (line: Line) => ReactNode }[] = [
        { title: 'Tickets', value: (line) => line.tickets },
        { title: 'Espèces', value: (line) => formatXaf(line.cash_xaf) },
        { title: 'Mobile money', value: (line) => formatXaf(line.mobile_money_xaf) },
        { title: 'Carte', className: 'hidden 2xl:table-cell', value: (line) => formatXaf(line.card_xaf) },
        { title: 'Crédit client', value: (line) => formatXaf(line.tab_xaf) },
        { title: 'Ventes', value: (line) => formatXaf(line.sales_xaf) },
        { title: 'Remb.', value: (line) => formatXaf(line.repayments_xaf) },
        { title: 'Encaissé', value: (line) => formatXaf(line.received_xaf) },
        { title: 'Remises', className: 'hidden 2xl:table-cell', value: (line) => formatXaf(line.discounts_xaf) },
        {
            title: 'Écarts',
            value: (line) => (
                <span className={line.discrepancy_xaf < 0 ? 'text-danger-ink' : undefined}>
                    {line.closings === 0 ? '—' : formatDiscrepancy(line.discrepancy_xaf)}
                </span>
            ),
        },
    ];

    return (
        <Table>
            <thead>
                <tr>
                    <Th className="px-2.5 lg:px-3">{first}</Th>
                    {columns.map((column) => (
                        <Th
                            key={column.title}
                            className={cx('px-2.5 text-right whitespace-nowrap lg:px-3', column.className)}
                        >
                            {column.title}
                        </Th>
                    ))}
                </tr>
            </thead>
            <tbody>
                {lines.map((line) => (
                    <Tr key={line.label}>
                        <Td className="px-2.5 whitespace-nowrap lg:px-3">{label(line)}</Td>
                        {columns.map((column) => (
                            <Td
                                key={column.title}
                                className={cx(
                                    'px-2.5 text-right whitespace-nowrap tabular-nums lg:px-3',
                                    column.className,
                                )}
                            >
                                {column.value(line)}
                            </Td>
                        ))}
                    </Tr>
                ))}
                <Tr>
                    <Td className="px-2.5 font-semibold lg:px-3">Total</Td>
                    {columns.map((column) => (
                        <Td
                            key={column.title}
                            className={cx(
                                'px-2.5 text-right font-semibold whitespace-nowrap tabular-nums lg:px-3',
                                column.className,
                            )}
                        >
                            {column.value(totals)}
                        </Td>
                    ))}
                </Tr>
            </tbody>
        </Table>
    );
}

function DateInput({
    label,
    value,
    min,
    max,
    onChange,
}: {
    label: string;
    value: string;
    min?: string;
    max?: string;
    onChange: (value: string) => void;
}) {
    return (
        <label className="flex flex-col gap-1.5 text-sm font-medium text-ink">
            {label}
            <input
                type="date"
                value={value}
                min={min}
                max={max}
                required
                onChange={(event) => onChange(event.target.value)}
                className="h-10 rounded-control border border-line-strong bg-surface px-3 text-sm text-ink tabular-nums focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
            />
        </label>
    );
}

function Total({
    label,
    icon,
    hint,
    tone,
    children,
}: {
    label: string;
    icon: LucideIcon;
    hint: string;
    tone?: 'danger';
    children: ReactNode;
}) {
    return (
        <Card className="flex flex-col gap-3 p-5">
            <div className="flex items-center justify-between">
                <p className="text-sm font-medium text-ink-muted">{label}</p>
                <Icon icon={icon} className="size-4 text-ink-subtle" />
            </div>
            <p
                className={cx(
                    'text-2xl font-semibold tabular-nums',
                    tone === 'danger' ? 'text-danger-ink' : 'text-ink',
                )}
            >
                {children}
            </p>
            <p className="text-xs text-ink-subtle">{hint}</p>
        </Card>
    );
}

ReportsShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
