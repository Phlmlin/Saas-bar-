import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SitePicker } from '@/components/navigation/SitePicker';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site has its own catalog and prices, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    return (
        <>
            <Head title="Catalogue" />
            <PageHeader
                title="Catalogue"
                description="Chaque établissement a son propre catalogue et ses propres prix. Choisissez l'établissement à gérer."
            />
            <SitePicker emptyHint="Ouvrez d'abord un établissement pour composer son catalogue." />
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
