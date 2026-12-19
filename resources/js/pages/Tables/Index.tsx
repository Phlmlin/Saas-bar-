import { Form, Head } from '@inertiajs/react';
import { Armchair, Check, Pencil, Plus, Trash2, Users, X } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { useCanWrite } from '@/hooks/useCanWrite';
import PilotageLayout from '@/layouts/PilotageLayout';
import type { CatalogEstablishment } from '@/types/catalog';
import type { DiningTable } from '@/types/tables';
import { byZone, tableStatuses } from '@/types/tables';

interface Props {
    establishment: CatalogEstablishment;
    tables: DiningTable[];
    suggested_zones: string[];
}

export default function TablesIndex({ establishment, tables, suggested_zones }: Props) {
    const canWrite = useCanWrite();
    const zones = byZone(tables);
    // Zones already in use come first in the suggestions, then the defaults.
    const zoneOptions = [...new Set([...zones.map(({ zone }) => zone), ...suggested_zones])];

    return (
        <>
            <Head title="Tables" />
            <PageHeader title="Tables" description={`Plan de salle de ${establishment.name}, par zone.`} />
            <datalist id="table-zones">
                {zoneOptions.map((zone) => (
                    <option key={zone} value={zone} />
                ))}
            </datalist>
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_20rem]">
                <div className="flex flex-col gap-6">
                    {zones.length === 0 ? (
                        <Card>
                            <EmptyState icon={Armchair} title="Aucune table">
                                Ajoutez les tables de la salle, de la terrasse ou de l'espace VIP.
                            </EmptyState>
                        </Card>
                    ) : (
                        zones.map(({ zone, tables: list }) => (
                            <section key={zone} className="flex flex-col gap-3">
                                <h2 className="flex items-baseline gap-2 text-base font-semibold text-ink">
                                    {zone}
                                    <span className="text-sm font-normal text-ink-subtle tabular-nums">
                                        {list.length} {list.length > 1 ? 'tables' : 'table'}
                                    </span>
                                </h2>
                                <ul className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
                                    {list.map((table) => (
                                        <li key={table.id}>
                                            <TableCard table={table} canWrite={canWrite} />
                                        </li>
                                    ))}
                                </ul>
                            </section>
                        ))
                    )}
                </div>
                {canWrite && <NewTable establishmentId={establishment.id} />}
            </div>
        </>
    );
}

function TableCard({ table, canWrite }: { table: DiningTable; canWrite: boolean }) {
    const [editing, setEditing] = useState(false);
    const status = tableStatuses[table.status];

    if (editing) {
        return (
            <Card className="p-4">
                <EditTable table={table} onDone={() => setEditing(false)} />
            </Card>
        );
    }

    return (
        <Card className="flex items-start justify-between gap-3 p-4">
            <div className="flex flex-col gap-1.5">
                <span className="font-medium text-ink">{table.name}</span>
                <span className="flex items-center gap-1.5 text-sm text-ink-muted">
                    <Icon icon={Users} />
                    {table.capacity ? (
                        <span className="tabular-nums">
                            {table.capacity} {table.capacity > 1 ? 'places' : 'place'}
                        </span>
                    ) : (
                        'Places non précisées'
                    )}
                </span>
                <Badge tone={status.tone}>{status.label}</Badge>
            </div>
            {canWrite && (
                <button type="button" onClick={() => setEditing(true)} className="p-1 text-ink-subtle hover:text-ink">
                    <Icon icon={Pencil} />
                    <span className="sr-only">Modifier {table.name}</span>
                </button>
            )}
        </Card>
    );
}

function TableFields({
    errors,
    table,
    idPrefix,
}: {
    errors: Record<string, string>;
    table?: DiningTable;
    idPrefix: string;
}) {
    return (
        <>
            <Field
                label="Nom"
                name="name"
                id={`${idPrefix}-name`}
                placeholder="Table 1"
                required
                maxLength={50}
                defaultValue={table?.name}
                error={errors.name}
            />
            <Field
                label="Zone"
                name="zone"
                id={`${idPrefix}-zone`}
                list="table-zones"
                placeholder="Salle, Terrasse, VIP…"
                required
                maxLength={50}
                defaultValue={table?.zone ?? 'Salle'}
                error={errors.zone}
            />
            <Field
                label="Places"
                name="capacity"
                id={`${idPrefix}-capacity`}
                type="number"
                inputMode="numeric"
                min={1}
                step={1}
                defaultValue={table?.capacity ?? undefined}
                error={errors.capacity}
                className="tabular-nums"
            />
        </>
    );
}

function NewTable({ establishmentId }: { establishmentId: number }) {
    return (
        <Card className="p-4">
            <h2 className="mb-3 text-sm font-semibold text-ink">Nouvelle table</h2>
            <Form
                action={`/establishments/${establishmentId}/tables`}
                method="post"
                resetOnSuccess={['name', 'capacity']}
                className="flex flex-col gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <TableFields errors={errors} idPrefix="new-table" />
                        <Button type="submit" icon={Plus} disabled={processing}>
                            Ajouter la table
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}

function EditTable({ table, onDone }: { table: DiningTable; onDone: () => void }) {
    return (
        <div className="flex flex-col gap-3">
            <Form action={`/tables/${table.id}`} method="put" onSuccess={onDone} className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <TableFields errors={errors} table={table} idPrefix={`table-${table.id}`} />
                        <div className="flex gap-2">
                            <Button type="submit" size="sm" icon={Check} disabled={processing}>
                                Enregistrer
                            </Button>
                            <Button variant="ghost" size="sm" icon={X} onClick={onDone}>
                                Annuler
                            </Button>
                        </div>
                    </>
                )}
            </Form>
            <Form action={`/tables/${table.id}`} method="delete" onSuccess={onDone}>
                {({ errors, processing }) => (
                    <>
                        <Button
                            type="submit"
                            variant="ghost"
                            size="sm"
                            icon={Trash2}
                            disabled={processing}
                            className="text-danger-ink"
                        >
                            Supprimer la table
                        </Button>
                        {errors.table && <p className="mt-1 text-sm text-danger-ink">{errors.table}</p>}
                    </>
                )}
            </Form>
        </div>
    );
}

TablesIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
