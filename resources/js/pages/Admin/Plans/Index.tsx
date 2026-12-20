import { Form, Head } from '@inertiajs/react';
import { Check, Package, Pencil, Plus, X } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatXaf } from '@/lib/format';

interface PlanRow {
    id: number;
    name: string;
    slug: string;
    price_monthly_xaf: number;
    price_yearly_xaf: number;
    max_establishments: number;
    is_active: boolean;
}

export default function AdminPlansIndex({ plans }: { plans: PlanRow[] }) {
    const [editingId, setEditingId] = useState<number | null>(null);

    return (
        <>
            <Head title="Forfaits" />
            <PageHeader
                title="Forfaits"
                description="Créez et gérez les forfaits proposés lors de la validation des paiements."
            />

            {plans.length === 0 ? (
                <Card>
                    <EmptyState icon={Package} title="Aucun forfait">
                        Créez un premier forfait ci-dessous pour pouvoir valider des paiements d'abonnement.
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Forfait</Th>
                            <Th className="text-right">Mensuel</Th>
                            <Th className="text-right">Annuel</Th>
                            <Th className="text-right">Sites max.</Th>
                            <Th>État</Th>
                            <Th>
                                <span className="sr-only">Actions</span>
                            </Th>
                        </tr>
                    </thead>
                    <tbody>
                        {plans.map((plan) =>
                            editingId === plan.id ? (
                                <Tr key={plan.id}>
                                    <Td colSpan={6}>
                                        <EditPlanForm plan={plan} onDone={() => setEditingId(null)} />
                                    </Td>
                                </Tr>
                            ) : (
                                <Tr key={plan.id}>
                                    <Td>
                                        <p className="font-medium text-ink">{plan.name}</p>
                                        <p className="text-xs text-ink-subtle">{plan.slug}</p>
                                    </Td>
                                    <Td className="text-right whitespace-nowrap tabular-nums">
                                        {formatXaf(plan.price_monthly_xaf)}
                                    </Td>
                                    <Td className="text-right whitespace-nowrap tabular-nums">
                                        {formatXaf(plan.price_yearly_xaf)}
                                    </Td>
                                    <Td className="text-right tabular-nums">{plan.max_establishments}</Td>
                                    <Td>
                                        <Badge tone={plan.is_active ? 'success' : 'neutral'}>
                                            {plan.is_active ? 'Actif' : 'Inactif'}
                                        </Badge>
                                    </Td>
                                    <Td className="text-right whitespace-nowrap">
                                        <div className="inline-flex items-center gap-2">
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                icon={Pencil}
                                                onClick={() => setEditingId(plan.id)}
                                            >
                                                Modifier
                                            </Button>
                                            <Form action={`/admin/plans/${plan.id}`} method="patch">
                                                {({ processing }) => (
                                                    <>
                                                        <input type="hidden" name="name" value={plan.name} />
                                                        <input type="hidden" name="slug" value={plan.slug} />
                                                        <input
                                                            type="hidden"
                                                            name="price_monthly_xaf"
                                                            value={plan.price_monthly_xaf}
                                                        />
                                                        <input
                                                            type="hidden"
                                                            name="price_yearly_xaf"
                                                            value={plan.price_yearly_xaf}
                                                        />
                                                        <input
                                                            type="hidden"
                                                            name="max_establishments"
                                                            value={plan.max_establishments}
                                                        />
                                                        <input
                                                            type="hidden"
                                                            name="is_active"
                                                            value={plan.is_active ? '0' : '1'}
                                                        />
                                                        <Button
                                                            type="submit"
                                                            variant="secondary"
                                                            size="sm"
                                                            disabled={processing}
                                                        >
                                                            {plan.is_active ? 'Désactiver' : 'Activer'}
                                                        </Button>
                                                    </>
                                                )}
                                            </Form>
                                        </div>
                                    </Td>
                                </Tr>
                            ),
                        )}
                    </tbody>
                </Table>
            )}

            <Card className="p-5">
                <h2 className="text-base font-semibold text-ink">Nouveau forfait</h2>
                <Form
                    action="/admin/plans"
                    method="post"
                    resetOnSuccess
                    className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Nom"
                                name="name"
                                required
                                maxLength={255}
                                placeholder="Ex. Multi-Bars"
                                error={errors.name}
                            />
                            <Field
                                label="Identifiant (slug)"
                                name="slug"
                                required
                                maxLength={100}
                                placeholder="Ex. multi-bars"
                                error={errors.slug}
                            />
                            <Field
                                label="Établissements max."
                                name="max_establishments"
                                type="number"
                                inputMode="numeric"
                                min={1}
                                max={1000}
                                step={1}
                                required
                                defaultValue={1}
                                error={errors.max_establishments}
                                className="tabular-nums"
                            />
                            <Field
                                label="Tarif mensuel (FCFA)"
                                name="price_monthly_xaf"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                step={1}
                                required
                                placeholder="15000"
                                error={errors.price_monthly_xaf}
                                className="tabular-nums"
                            />
                            <Field
                                label="Tarif annuel (FCFA)"
                                name="price_yearly_xaf"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                step={1}
                                required
                                placeholder="150000"
                                error={errors.price_yearly_xaf}
                                className="tabular-nums"
                            />
                            <SelectField label="État" name="is_active" defaultValue="1" error={errors.is_active}>
                                <option value="1">Actif</option>
                                <option value="0">Inactif</option>
                            </SelectField>
                            <div className="sm:col-span-2 lg:col-span-3">
                                <Button type="submit" icon={Plus} disabled={processing}>
                                    {processing ? 'Création…' : 'Créer le forfait'}
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

function EditPlanForm({ plan, onDone }: { plan: PlanRow; onDone: () => void }) {
    return (
        <Form
            action={`/admin/plans/${plan.id}`}
            method="patch"
            onSuccess={onDone}
            className="grid gap-4 py-2 sm:grid-cols-2 lg:grid-cols-3"
        >
            {({ errors, processing }) => (
                <>
                    <Field
                        label="Nom"
                        name="name"
                        id={`plan-${plan.id}-name`}
                        required
                        defaultValue={plan.name}
                        error={errors.name}
                    />
                    <Field
                        label="Identifiant"
                        name="slug"
                        id={`plan-${plan.id}-slug`}
                        required
                        defaultValue={plan.slug}
                        error={errors.slug}
                    />
                    <Field
                        label="Établissements max."
                        name="max_establishments"
                        id={`plan-${plan.id}-max`}
                        type="number"
                        min={1}
                        max={1000}
                        step={1}
                        required
                        defaultValue={plan.max_establishments}
                        error={errors.max_establishments}
                        className="tabular-nums"
                    />
                    <Field
                        label="Mensuel (FCFA)"
                        name="price_monthly_xaf"
                        id={`plan-${plan.id}-monthly`}
                        type="number"
                        min={0}
                        step={1}
                        required
                        defaultValue={plan.price_monthly_xaf}
                        error={errors.price_monthly_xaf}
                        className="tabular-nums"
                    />
                    <Field
                        label="Annuel (FCFA)"
                        name="price_yearly_xaf"
                        id={`plan-${plan.id}-yearly`}
                        type="number"
                        min={0}
                        step={1}
                        required
                        defaultValue={plan.price_yearly_xaf}
                        error={errors.price_yearly_xaf}
                        className="tabular-nums"
                    />
                    <SelectField
                        label="État"
                        name="is_active"
                        id={`plan-${plan.id}-active`}
                        defaultValue={plan.is_active ? '1' : '0'}
                        error={errors.is_active}
                    >
                        <option value="1">Actif</option>
                        <option value="0">Inactif</option>
                    </SelectField>
                    <div className="flex flex-wrap gap-2 sm:col-span-2 lg:col-span-3">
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
    );
}

AdminPlansIndex.layout = (page: ReactNode) => <AdminLayout>{page}</AdminLayout>;
