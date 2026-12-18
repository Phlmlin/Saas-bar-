import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SitePicker } from '@/components/navigation/SitePicker';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site keeps its own stock, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    return (
        <>
            <Head title="Stocks" />
            <PageHeader
                title="Stocks"
                description="Chaque établissement tient son propre stock. Choisissez l'établissement à suivre."
            />
            <SitePicker emptyHint="Ouvrez d'abord un établissement pour suivre son stock." />
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
