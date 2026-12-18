import { Head, router, usePage } from '@inertiajs/react';
import { ChevronRight, Store } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';

/** Each site has its own catalog and prices, so an owner looking at every site picks one. */
export default function SelectEstablishment() {
    const { tenant } = usePage().props;
    const sites = tenant?.establishments ?? [];

    // The server sends the owner back to /catalog, which now opens the chosen site.
    const open = (id: number) => router.put('/current-establishment', { establishment_id: id });

    return (
        <>
            <Head title="Catalogue" />
            <PageHeader
                title="Catalogue"
                description="Chaque établissement a son propre catalogue et ses propres prix. Choisissez l'établissement à gérer."
            />
            <Card>
                {sites.length === 0 ? (
                    <EmptyState icon={Store} title="Aucun établissement">
                        Ouvrez d'abord un établissement pour composer son catalogue.
                    </EmptyState>
                ) : (
                    <ul className="divide-y divide-line">
                        {sites.map((site) => (
                            <li key={site.id}>
                                <button
                                    type="button"
                                    onClick={() => open(site.id)}
                                    className="flex w-full items-center gap-3 px-5 py-4 text-left hover:bg-surface-muted"
                                >
                                    <Icon icon={Store} className="size-5 text-ink-subtle" />
                                    <span className="flex-1">
                                        <span className="block text-sm font-medium text-ink">{site.name}</span>
                                        {site.city && (
                                            <span className="block text-xs text-ink-subtle">{site.city}</span>
                                        )}
                                    </span>
                                    <Icon icon={ChevronRight} className="text-ink-subtle" />
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </Card>
        </>
    );
}

SelectEstablishment.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
