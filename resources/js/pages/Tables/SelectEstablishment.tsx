import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SitePicker } from '@/components/navigation/SitePicker';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site has its own floor plan, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    return (
        <>
            <Head title="Tables" />
            <PageHeader
                title="Tables"
                description="Chaque établissement a son propre plan de salle. Choisissez l'établissement à aménager."
            />
            <SitePicker emptyHint="Ouvrez d'abord un établissement pour composer son plan de salle." />
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
