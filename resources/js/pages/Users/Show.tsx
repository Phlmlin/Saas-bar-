import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { DetailList } from '@/components/ui/DetailList';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import { roleLabels } from '@/lib/roles';

import type { Member } from './Index';

export default function UserShow({ user }: { user: Member }) {
    const { tenant } = usePage().props;
    const site = tenant?.establishments.find((site) => site.id === user.establishment_id);

    return (
        <>
            <Head title={user.name} />
            <PageHeader
                title={user.name}
                description={roleLabels[user.role]}
                actions={
                    <Badge tone={user.is_active ? 'success' : 'neutral'}>
                        {user.is_active ? 'Actif' : 'Désactivé'}
                    </Badge>
                }
            />
            <DetailList
                items={[
                    { label: 'Adresse e-mail', value: user.email },
                    { label: 'Téléphone', value: user.phone },
                    { label: 'Établissement', value: site?.name ?? (user.role === 'owner' ? 'Tous' : null) },
                ]}
            />
        </>
    );
}

UserShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
