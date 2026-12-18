import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { DetailList } from '@/components/ui/DetailList';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

import type { Establishment } from './Index';

export default function EstablishmentShow({ establishment }: { establishment: Establishment }) {
    return (
        <>
            <Head title={establishment.name} />
            <PageHeader
                title={establishment.name}
                actions={
                    <Badge tone={establishment.is_active ? 'success' : 'neutral'}>
                        {establishment.is_active ? 'Ouvert' : 'Fermé'}
                    </Badge>
                }
            />
            <DetailList
                items={[
                    { label: 'Ville', value: establishment.city },
                    { label: 'Adresse', value: establishment.address },
                    { label: 'Téléphone', value: establishment.phone },
                ]}
            />
        </>
    );
}

EstablishmentShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
