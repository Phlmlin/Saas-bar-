import { Head, usePage } from '@inertiajs/react';
import { BellRing, ClipboardList, Scale, Wallet } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card } from '@/components/ui/Card';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

const indicators: { label: string; icon: LucideIcon }[] = [
    { label: 'Chiffre du jour', icon: Wallet },
    { label: 'Écarts de caisse', icon: Scale },
    { label: 'Commandes en cours', icon: ClipboardList },
    { label: 'Alertes actives', icon: BellRing },
];

export default function Dashboard() {
    const { tenant } = usePage().props;
    const site = tenant?.establishments.find((site) => site.id === tenant.current_establishment_id);

    return (
        <>
            <Head title="Tableau de bord" />
            <PageHeader title="Tableau de bord" description={site ? site.name : 'Tous mes établissements'} />

            <section aria-label="Indicateurs" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                {indicators.map(({ label, icon }) => (
                    <Card key={label} className="flex flex-col gap-3 p-5">
                        <div className="flex items-center justify-between">
                            <p className="text-sm font-medium text-ink-muted">{label}</p>
                            <Icon icon={icon} className="size-4 text-ink-subtle" />
                        </div>
                        <p className="text-2xl font-semibold text-ink-subtle tabular-nums">—</p>
                        <p className="text-xs text-ink-subtle">Disponible avec la caisse</p>
                    </Card>
                ))}
            </section>
        </>
    );
}

Dashboard.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
