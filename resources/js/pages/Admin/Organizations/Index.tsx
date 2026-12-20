import { Form, Head } from '@inertiajs/react';
import { BadgeCheck, Landmark, Plus } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button, ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import AdminLayout from '@/layouts/AdminLayout';
import { formatDate } from '@/lib/dates';
import { statusLabels, statusTones } from '@/lib/roles';
import type { OrganizationStatus } from '@/types';

interface Organization {
    id: number;
    name: string;
    owner_name: string;
    phone: string | null;
    email: string | null;
    status: OrganizationStatus;
    max_establishments: number;
    establishments_used: number;
    subscription: { plan_name: string; ends_at: string } | null;
}

const statuses: OrganizationStatus[] = ['trial', 'active', 'grace_period', 'read_only', 'suspended'];

export default function OrganizationsIndex({ organizations }: { organizations: Organization[] }) {
    const [statusTarget, setStatusTarget] = useState<Organization | null>(null);

    return (
        <>
            <Head title="Organisations" />
            <PageHeader
                title="Organisations"
                description="Clients de la plateforme et état de leur abonnement."
                actions={
                    <ButtonLink href="/admin/organizations/create" icon={Plus}>
                        Nouvelle organisation
                    </ButtonLink>
                }
            />
            {statusTarget && (
                <Card className="p-5">
                    <h2 className="text-base font-semibold text-ink">Changer le statut · {statusTarget.name}</h2>
                    <Form
                        key={statusTarget.id}
                        action={`/admin/organizations/${statusTarget.id}/status`}
                        method="patch"
                        onSuccess={() => setStatusTarget(null)}
                        className="mt-4 grid gap-4 sm:grid-cols-3"
                    >
                        {({ errors, processing }) => (
                            <>
                                <SelectField
                                    label="Nouveau statut"
                                    name="status"
                                    defaultValue={statusTarget.status}
                                    error={errors.status}
                                >
                                    {statuses.map((value) => (
                                        <option key={value} value={value}>
                                            {statusLabels[value]}
                                        </option>
                                    ))}
                                </SelectField>
                                <div className="sm:col-span-2">
                                    <Field
                                        label="Motif (facultatif)"
                                        name="reason"
                                        maxLength={500}
                                        placeholder="Ex. Impayé après période de grâce, suspension demandée…"
                                        error={errors.reason}
                                    />
                                </div>
                                <div className="flex flex-wrap items-center gap-2 sm:col-span-3">
                                    <Button type="submit" size="sm" disabled={processing}>
                                        {processing ? 'Enregistrement…' : 'Enregistrer le statut'}
                                    </Button>
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="sm"
                                        onClick={() => setStatusTarget(null)}
                                    >
                                        Annuler
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>
            )}
            {organizations.length === 0 ? (
                <Card>
                    <EmptyState icon={Landmark} title="Aucune organisation">
                        Créez une première organisation cliente avec le bouton « Nouvelle organisation ».
                    </EmptyState>
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th className="px-3">Organisation</Th>
                            <Th className="px-3">Abonnement</Th>
                            <Th className="px-3 text-right whitespace-nowrap">Sites</Th>
                            <Th className="px-3">Statut</Th>
                            <Th className="px-3 text-right">
                                <span className="sr-only">Actions</span>
                            </Th>
                        </tr>
                    </thead>
                    <tbody>
                        {organizations.map((organization) => (
                            <Tr key={organization.id}>
                                <Td className="px-3">
                                    <p className="font-medium text-ink">{organization.name}</p>
                                    <p className="text-xs text-ink-muted">
                                        {organization.owner_name}
                                        {(organization.email || organization.phone) &&
                                            ` · ${organization.email ?? organization.phone}`}
                                    </p>
                                </Td>
                                <Td className="px-3 text-sm text-ink-muted">
                                    {organization.subscription ? (
                                        <>
                                            <span className="font-medium text-ink">
                                                {organization.subscription.plan_name}
                                            </span>
                                            <span className="block text-xs tabular-nums">
                                                jusqu'au {formatDate(organization.subscription.ends_at)}
                                            </span>
                                        </>
                                    ) : (
                                        'Aucun'
                                    )}
                                </Td>
                                <Td className="px-3 text-right whitespace-nowrap tabular-nums">
                                    {organization.establishments_used} / {organization.max_establishments}
                                </Td>
                                <Td className="px-3 whitespace-nowrap">
                                    <Badge tone={statusTones[organization.status]}>
                                        {statusLabels[organization.status]}
                                    </Badge>
                                </Td>
                                <Td className="px-3 text-right whitespace-nowrap">
                                    <div className="inline-flex items-center gap-1.5">
                                        <Button variant="ghost" size="sm" onClick={() => setStatusTarget(organization)}>
                                            Statut
                                        </Button>
                                        <ButtonLink
                                            href={`/admin/organizations/${organization.id}/subscriptions/create`}
                                            variant="secondary"
                                            size="sm"
                                            icon={BadgeCheck}
                                        >
                                            Paiement
                                        </ButtonLink>
                                    </div>
                                </Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}
        </>
    );
}

OrganizationsIndex.layout = (page: ReactNode) => <AdminLayout>{page}</AdminLayout>;
