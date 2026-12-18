import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { PageHeader } from '@/components/ui/PageHeader';
import AdminLayout from '@/layouts/AdminLayout';
import { statusLabels, statusTones } from '@/lib/roles';
import type { OrganizationStatus } from '@/types';

interface Props {
    statuses: { status: OrganizationStatus; count: number }[];
}

export default function AdminDashboard({ statuses }: Props) {
    const total = statuses.reduce((sum, { count }) => sum + count, 0);

    return (
        <>
            <Head title="Administration" />
            <PageHeader
                title="Vue d'ensemble"
                description={`${total} organisation${total > 1 ? 's' : ''} cliente${total > 1 ? 's' : ''}`}
            />
            <section aria-label="Organisations par statut" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-5">
                {statuses.map(({ status, count }) => (
                    <Card key={status} className="flex flex-col gap-3 p-5">
                        <Badge tone={statusTones[status]}>{statusLabels[status]}</Badge>
                        <p className="text-2xl font-semibold tabular-nums">{count}</p>
                    </Card>
                ))}
            </section>
        </>
    );
}

AdminDashboard.layout = (page: ReactNode) => <AdminLayout>{page}</AdminLayout>;
