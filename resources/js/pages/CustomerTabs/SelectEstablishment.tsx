import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SitePicker } from '@/components/navigation/SitePicker';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site keeps its own tabs, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    return (
        <>
            <Head title="Ardoises" />
            <PageHeader
                title="Ardoises"
                description="Chaque établissement suit les ardoises de ses clients. Choisissez l'établissement à consulter."
            />
            <SitePicker emptyHint="Ouvrez d'abord un établissement pour suivre ses ardoises." />
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
