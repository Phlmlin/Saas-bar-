import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { DetailList } from '@/components/ui/DetailList';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import { statusLabels, statusTones } from '@/lib/roles';
import type { OrganizationStatus } from '@/types';

interface Organization {
    name: string;
    owner_name: string;
    phone: string | null;
    email: string | null;
    status: OrganizationStatus;
    max_establishments: number;
}

export default function OrganizationShow({ organization }: { organization: Organization }) {
    return (
        <>
            <Head title="Entreprise" />
            <PageHeader
                title={organization.name}
                description="Informations de votre entreprise"
                actions={<Badge tone={statusTones[organization.status]}>{statusLabels[organization.status]}</Badge>}
            />
            <DetailList
                items={[
                    { label: 'Propriétaire', value: organization.owner_name },
                    { label: 'Adresse e-mail', value: organization.email },
                    { label: 'Téléphone', value: organization.phone },
                    {
                        label: 'Établissements inclus',
                        value: <span className="tabular-nums">{organization.max_establishments}</span>,
                    },
                ]}
            />
        </>
    );
}

OrganizationShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
