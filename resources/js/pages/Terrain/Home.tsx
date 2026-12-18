import { Head, usePage } from '@inertiajs/react';
import { MonitorSmartphone } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import TerrainLayout from '@/layouts/TerrainLayout';
import { roleLabels } from '@/lib/roles';

export default function TerrainHome() {
    const user = usePage().props.auth.user;

    return (
        <>
            <Head title="Espace terrain" />
            <Card className="flex flex-1 items-center justify-center">
                <EmptyState
                    icon={MonitorSmartphone}
                    title={`Espace ${user ? roleLabels[user.role].toLowerCase() : 'terrain'}`}
                >
                    Les écrans de caisse, de bar et de cuisine arriveront ici dans les prochaines versions.
                </EmptyState>
            </Card>
        </>
    );
}

TerrainHome.layout = (page: ReactNode) => <TerrainLayout>{page}</TerrainLayout>;
