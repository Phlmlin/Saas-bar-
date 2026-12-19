import { Head } from '@inertiajs/react';
import { BadgeCheck, Landmark } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import AdminLayout from '@/layouts/AdminLayout';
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
}

export default function OrganizationsIndex({ organizations }: { organizations: Organization[] }) {
    return (
        <>
            <Head title="Organisations" />
            <PageHeader title="Organisations" description="Clients de la plateforme et état de leur abonnement." />
            {organizations.length === 0 ? (
                <Card>
                    <EmptyState icon={Landmark} title="Aucune organisation" />
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Organisation</Th>
                            <Th>Propriétaire</Th>
                            <Th>Contact</Th>
                            <Th className="text-right">Sites max.</Th>
                            <Th>Statut</Th>
                            <Th>
                                <span className="sr-only">Actions</span>
                            </Th>
                        </tr>
                    </thead>
                    <tbody>
                        {organizations.map((organization) => (
                            <Tr key={organization.id}>
                                <Td className="font-medium">{organization.name}</Td>
                                <Td>{organization.owner_name}</Td>
                                <Td className="text-ink-muted">{organization.email ?? organization.phone ?? '—'}</Td>
                                <Td className="text-right tabular-nums">{organization.max_establishments}</Td>
                                <Td>
                                    <Badge tone={statusTones[organization.status]}>
                                        {statusLabels[organization.status]}
                                    </Badge>
                                </Td>
                                <Td className="text-right">
                                    <ButtonLink
                                        href={`/admin/organizations/${organization.id}/subscriptions/create`}
                                        variant="secondary"
                                        size="sm"
                                        icon={BadgeCheck}
                                    >
                                        Valider un paiement
                                    </ButtonLink>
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
