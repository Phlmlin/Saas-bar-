import { router, usePage } from '@inertiajs/react';
import { ChevronsUpDown, Store } from 'lucide-react';

import { Icon } from '@/components/ui/Icon';

const ALL = 'all';

/**
 * The owner chooses between all of their sites and one of them; a manager or staff member is
 * tied to their site and only sees its name.
 */
export function EstablishmentSwitcher() {
    const { auth, tenant } = usePage().props;

    if (!tenant || tenant.establishments.length === 0) {
        return null;
    }

    const current = tenant.establishments.find((site) => site.id === tenant.current_establishment_id);

    if (auth.user?.role !== 'owner') {
        return (
            <div className="flex items-center gap-2 rounded-control border border-line bg-surface px-3 py-2 text-sm">
                <Icon icon={Store} className="size-4 text-ink-subtle" />
                <span className="truncate font-medium text-ink">{current?.name ?? tenant.establishments[0].name}</span>
            </div>
        );
    }

    return (
        <div className="relative">
            <label htmlFor="establishment-switcher" className="sr-only">
                Établissement affiché
            </label>
            <Icon
                icon={Store}
                className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-ink-subtle"
            />
            <select
                id="establishment-switcher"
                value={current ? String(current.id) : ALL}
                onChange={(event) => {
                    const value = event.target.value;
                    router.put(
                        '/current-establishment',
                        { establishment_id: value === ALL ? null : Number(value) },
                        { preserveScroll: true },
                    );
                }}
                className="h-10 w-full appearance-none truncate rounded-control border border-line-strong bg-surface pr-9 pl-9 text-sm font-medium text-ink hover:bg-surface-muted focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
            >
                <option value={ALL}>Tous mes établissements</option>
                {tenant.establishments.map((site) => (
                    <option key={site.id} value={site.id}>
                        {site.city ? `${site.name} (${site.city})` : site.name}
                    </option>
                ))}
            </select>
            <Icon
                icon={ChevronsUpDown}
                className="pointer-events-none absolute top-1/2 right-3 size-4 -translate-y-1/2 text-ink-subtle"
            />
        </div>
    );
}
