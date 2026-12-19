import { Head, usePage } from '@inertiajs/react';
import { Armchair, MonitorSmartphone, Users } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import TerrainLayout from '@/layouts/TerrainLayout';
import { roleLabels } from '@/lib/roles';
import type { DiningTable, TableStatus } from '@/types/tables';
import { byZone, tableStatuses } from '@/types/tables';

interface Props {
    /** Sent only to the staff who serve guests; the bar and the kitchen get `null`. */
    tables: DiningTable[] | null;
}

export default function TerrainHome({ tables }: Props) {
    const user = usePage().props.auth.user;

    if (tables === null) {
        return (
            <>
                <Head title="Espace terrain" />
                <Card className="flex flex-1 items-center justify-center">
                    <EmptyState
                        icon={MonitorSmartphone}
                        title={`Espace ${user ? roleLabels[user.role].toLowerCase() : 'terrain'}`}
                    >
                        Les écrans de bar et de cuisine arriveront ici dans les prochaines versions.
                    </EmptyState>
                </Card>
            </>
        );
    }

    return (
        <>
            <Head title="Plan de salle" />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-lg font-semibold">Plan de salle</h1>
                <Legend />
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

/** Read-only for now: taking an order from a table comes with the point of sale. */
function TableTile({ table }: { table: DiningTable }) {
    return (
        <div
            className={cx(
                'flex min-h-touch-lg flex-col justify-between gap-2 rounded-card border-2 p-3',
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
        </div>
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
