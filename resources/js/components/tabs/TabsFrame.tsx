import { usePage } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import { ButtonLink } from '@/components/ui/Button';
import PilotageLayout from '@/layouts/PilotageLayout';
import TerrainLayout from '@/layouts/TerrainLayout';

/**
 * Tabs are kept by the managers in the light back office and used by the till staff on the
 * floor, so the frame follows the role. It is rendered by the page: a `.layout` function does
 * not see the page props.
 */
export function TabsFrame({ children }: { children: ReactNode }) {
    const role = usePage().props.auth.user?.role;

    if (role === 'owner' || role === 'manager') {
        return <PilotageLayout>{children}</PilotageLayout>;
    }

    return (
        <TerrainLayout>
            <div className="mx-auto flex w-full max-w-5xl flex-col gap-4">
                <div>
                    <ButtonLink href="/terrain" variant="ghost" icon={ArrowLeft}>
                        Accueil terrain
                    </ButtonLink>
                </div>
                {children}
            </div>
        </TerrainLayout>
    );
}
