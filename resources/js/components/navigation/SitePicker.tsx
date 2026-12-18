import { router, usePage } from '@inertiajs/react';
import { ChevronRight, Store } from 'lucide-react';

import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';

/**
 * Lists the owner's sites for pages that work on one site at a time. Picking one selects it for
 * the session; the server then sends the owner back to the page, which opens on that site.
 */
export function SitePicker({ emptyHint }: { emptyHint: string }) {
    const { tenant } = usePage().props;
    const sites = tenant?.establishments ?? [];

    const open = (id: number) => router.put('/current-establishment', { establishment_id: id });

    return (
        <Card>
            {sites.length === 0 ? (
                <EmptyState icon={Store} title="Aucun établissement">
                    {emptyHint}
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
                                    {site.city && <span className="block text-xs text-ink-subtle">{site.city}</span>}
                                </span>
                                <Icon icon={ChevronRight} className="text-ink-subtle" />
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </Card>
    );
}
