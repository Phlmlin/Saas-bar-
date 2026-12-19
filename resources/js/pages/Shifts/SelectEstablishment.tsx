import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SitePicker } from '@/components/navigation/SitePicker';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site has its own till, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    return (
        <>
            <Head title="Clôtures de caisse" />
            <PageHeader
                title="Clôtures de caisse"
                description="Chaque établissement a sa propre caisse. Choisissez l'établissement à contrôler."
            />
            <SitePicker emptyHint="Ouvrez d'abord un établissement pour suivre ses clôtures de caisse." />
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
