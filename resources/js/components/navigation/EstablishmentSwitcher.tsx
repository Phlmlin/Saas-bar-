import { router, usePage } from '@inertiajs/react';
import { Check, ChevronsUpDown, Store } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { cx } from '@/components/ui/cx';
import { Icon } from '@/components/ui/Icon';

const ALL = 'all';

/**
 * The owner chooses between all of their sites and one of them; a manager or staff member is
 * tied to their site and only sees its name. Rendered as a custom button menu so no browser draws
 * a duplicate native select arrow over the icon.
 */
export function EstablishmentSwitcher() {
    const { auth, tenant } = usePage().props;
    const [open, setOpen] = useState(false);
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (!open) {
            return;
        }
        const closeOnOutside = (event: MouseEvent) => {
            if (ref.current && !ref.current.contains(event.target as Node)) {
                setOpen(false);
            }
        };
        const closeOnEscape = (event: KeyboardEvent) => {
            if (event.key === 'Escape') {
                setOpen(false);
            }
        };
        document.addEventListener('mousedown', closeOnOutside);
        document.addEventListener('keydown', closeOnEscape);
        return () => {
            document.removeEventListener('mousedown', closeOnOutside);
            document.removeEventListener('keydown', closeOnEscape);
        };
    }, [open]);

    if (!tenant || tenant.establishments.length === 0) {
        return null;
    }

    const current = tenant.establishments.find((site) => site.id === tenant.current_establishment_id);

    if (auth.user?.role !== 'owner') {
        return (
            <div className="flex items-center gap-2 rounded-control border border-line bg-surface px-3 py-2 text-sm">
                <Icon icon={Store} className="size-4 shrink-0 text-ink-subtle" />
                <span className="truncate font-medium text-ink">{current?.name ?? tenant.establishments[0].name}</span>
            </div>
        );
    }

    const currentLabel = current
        ? current.city
            ? `${current.name} (${current.city})`
            : current.name
        : 'Tous mes bars';

    function select(value: string) {
        setOpen(false);
        router.put(
            '/current-establishment',
            { establishment_id: value === ALL ? null : Number(value) },
            { preserveScroll: true },
        );
    }

    return (
        <div ref={ref} className="relative">
            <button
                type="button"
                aria-haspopup="listbox"
                aria-expanded={open}
                aria-label="Choisir un bar"
                onClick={() => setOpen((value) => !value)}
                className="flex h-10 w-full items-center gap-2.5 rounded-control border border-line-strong bg-surface px-3 text-left text-sm font-medium text-ink transition-colors hover:bg-surface-muted focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
            >
                <Icon icon={Store} className="size-4 shrink-0 text-primary" />
                <span className="min-w-0 flex-1 truncate">{currentLabel}</span>
                <Icon icon={ChevronsUpDown} className="size-4 shrink-0 text-ink-subtle" />
            </button>

            {open && (
                <ul
                    role="listbox"
                    aria-label="Mes bars"
                    className="animate-panel-in absolute right-0 left-0 z-40 mt-1.5 flex max-h-64 flex-col gap-0.5 overflow-y-auto rounded-card border border-line bg-surface p-1 shadow-[var(--shadow-card-hover)]"
                >
                    <Option active={!current} label="Tous mes bars" onClick={() => select(ALL)} />
                    {tenant.establishments.map((site) => (
                        <Option
                            key={site.id}
                            active={current?.id === site.id}
                            label={site.city ? `${site.name} (${site.city})` : site.name}
                            onClick={() => select(String(site.id))}
                        />
                    ))}
                </ul>
            )}
        </div>
    );
}

function Option({ active, label, onClick }: { active: boolean; label: string; onClick: () => void }) {
    return (
        <li role="option" aria-selected={active}>
            <button
                type="button"
                onClick={onClick}
                className={cx(
                    'flex w-full items-center justify-between gap-2 rounded-control px-2.5 py-2 text-left text-sm transition-colors',
                    active ? 'bg-primary-soft font-medium text-primary' : 'text-ink hover:bg-surface-muted',
                )}
            >
                <span className="min-w-0 truncate">{label}</span>
                {active && <Icon icon={Check} className="size-3.5 shrink-0 text-primary" />}
            </button>
        </li>
    );
}
