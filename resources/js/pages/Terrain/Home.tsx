import { Form, Head, Link, usePage } from '@inertiajs/react';
import {
    Armchair,
    Banknote,
    ChefHat,
    LockKeyhole,
    MonitorSmartphone,
    NotebookPen,
    ShoppingBasket,
    Users,
} from 'lucide-react';
import type { ReactNode } from 'react';

import { AmountField } from '@/components/shifts/AmountField';
import { Banner } from '@/components/ui/Banner';
import { Button, ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import { useCanWrite } from '@/hooks/useCanWrite';
import TerrainLayout from '@/layouts/TerrainLayout';
import { formatDateTime } from '@/lib/dates';
import { roleLabels } from '@/lib/roles';
import type { Till } from '@/types/shifts';
import type { DiningTable, TableStatus } from '@/types/tables';
import { byZone, tableStatuses } from '@/types/tables';

interface Props {
    /** Sent only to the staff who serve guests; the bar and the kitchen get `null`. */
    tables: DiningTable[] | null;
    /** Sent only to those who keep the till: the cashiers and the manager. */
    till: Till | null;
}

export default function TerrainHome({ tables, till }: Props) {
    const user = usePage().props.auth.user;

    if (tables === null) {
        return (
            <>
                <Head title="Espace terrain" />
                <Card className="flex flex-1 flex-col items-center justify-center gap-4">
                    <EmptyState
                        icon={MonitorSmartphone}
                        title={`Espace ${user ? roleLabels[user.role].toLowerCase() : 'terrain'}`}
                    >
                        Les commandes à préparer s'affichent sur votre écran de préparation.
                    </EmptyState>
                    <ButtonLink href="/preparation" size="touch" icon={ChefHat}>
                        Ouvrir l'écran de préparation
                    </ButtonLink>
                </Card>
            </>
        );
    }

    return (
        <>
            <Head title="Plan de salle" />
            {till && <TillCard till={till} />}
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-lg font-semibold">Plan de salle</h1>
                <div className="flex flex-wrap items-center gap-4">
                    <Legend />
                    <ButtonLink href="/customer-tabs" variant="secondary" size="touch" icon={NotebookPen}>
                        Crédits clients
                    </ButtonLink>
                    <ButtonLink href="/pos" size="touch" icon={ShoppingBasket}>
                        Caisse rapide
                    </ButtonLink>
                </div>
            </div>
            {tables.length === 0 ? (
                <Card className="flex flex-1 items-center justify-center">
                    <EmptyState icon={Armchair} title="Aucune table">
                        Le gérant n'a pas encore composé le plan de salle de cet établissement.
                    </EmptyState>
                </Card>
            ) : (
                byZone(tables).map(({ zone, tables: list }) => (
                    <section key={zone} className="flex flex-col gap-2">
                        <h2 className="text-sm font-medium tracking-wide text-ink-subtle uppercase">{zone}</h2>
                        <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5 xl:grid-cols-6">
                            {list.map((table) => (
                                <li key={table.id}>
                                    <TableTile table={table} />
                                </li>
                            ))}
                        </ul>
                    </section>
                ))
            )}
        </>
    );
}

/** Opens the site's till with its float, or leads to the blind closing of the open one. */
function TillCard({ till }: { till: Till }) {
    const canWrite = useCanWrite();
    const errors = (usePage().props.errors ?? {}) as Record<string, string>;

    if (till.open) {
        return (
            <div className="flex flex-col gap-3">
                {errors.opening_float_xaf && <Banner tone="warning">{errors.opening_float_xaf}</Banner>}
                <Card className="flex flex-wrap items-center justify-between gap-4 p-4">
                    <div className="flex items-center gap-3">
                        <span className="flex size-10 items-center justify-center rounded-full bg-success-soft text-success">
                            <Icon icon={Banknote} className="size-5" />
                        </span>
                        <div>
                            <p className="text-base font-semibold">Caisse ouverte</p>
                            <p className="text-sm text-ink-muted">
                                Depuis le {formatDateTime(till.open.opened_at)}
                                {till.open.opened_by && ` par ${till.open.opened_by}`}
                            </p>
                        </div>
                    </div>
                    <ButtonLink href={`/shifts/${till.open.id}/closure/create`} size="touch" icon={LockKeyhole}>
                        Clôturer la caisse
                    </ButtonLink>
                </Card>
            </div>
        );
    }

    return (
        <Card className="p-4">
            <Form
                action={`/establishments/${till.establishment_id}/shifts`}
                method="post"
                className="flex flex-wrap items-end gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="min-w-60 flex-1">
                            <AmountField
                                label="Monnaie de départ"
                                name="opening_float_xaf"
                                required
                                disabled={!canWrite}
                                error={errors.opening_float_xaf}
                            />
                        </div>
                        <Button type="submit" size="touch" icon={Banknote} disabled={!canWrite || processing}>
                            Ouvrir la caisse
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}

const tileStyles: Record<TableStatus, string> = {
    free: 'border-success/50 bg-success-soft',
    occupied: 'border-primary/60 bg-primary-soft',
    bill_requested: 'border-warning/60 bg-warning-soft',
};

const dotStyles: Record<TableStatus, string> = {
    free: 'bg-success',
    occupied: 'bg-primary',
    bill_requested: 'bg-warning',
};

/** Opens the till on the table: its running bill, or a new one there. */
function TableTile({ table }: { table: DiningTable }) {
    return (
        <Link
            href={`/pos?table=${table.id}`}
            className={cx(
                'flex min-h-touch-lg flex-col justify-between gap-2 rounded-card border-2 p-3 hover:brightness-125',
                tileStyles[table.status],
            )}
        >
            <span className="text-base font-semibold text-ink">{table.name}</span>
            <span className="flex items-center justify-between gap-2 text-sm text-ink-muted">
                <span className="flex items-center gap-1.5">
                    <span aria-hidden="true" className={cx('size-2 rounded-full', dotStyles[table.status])} />
                    {tableStatuses[table.status].label}
                </span>
                {table.capacity && (
                    <span className="flex items-center gap-1 tabular-nums">
                        <Icon icon={Users} />
                        {table.capacity}
                    </span>
                )}
            </span>
        </Link>
    );
}

function Legend() {
    return (
        <ul className="flex flex-wrap gap-4 text-sm text-ink-muted">
            {(Object.keys(tableStatuses) as TableStatus[]).map((status) => (
                <li key={status} className="flex items-center gap-1.5">
                    <span aria-hidden="true" className={cx('size-2.5 rounded-full', dotStyles[status])} />
                    {tableStatuses[status].label}
                </li>
            ))}
        </ul>
    );
}

TerrainHome.layout = (page: ReactNode) => <TerrainLayout>{page}</TerrainLayout>;
