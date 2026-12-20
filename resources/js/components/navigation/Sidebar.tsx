import { Link, usePage } from '@inertiajs/react';

import { BrandMark } from '@/components/ui/BrandMark';
import { Icon } from '@/components/ui/Icon';
import { cx } from '@/components/ui/cx';
import { isCurrent, navigationFor } from '@/lib/navigation';

import { EstablishmentSwitcher } from './EstablishmentSwitcher';
import { UserMenu } from './UserMenu';

export function Sidebar({ admin = false }: { admin?: boolean }) {
    const { auth, tenant, name } = usePage().props;
    const url = usePage().url;

    if (!auth.user) {
        return null;
    }

    const groups = navigationFor(auth.user, tenant);

    return (
        <div className="flex h-full min-h-0 flex-1 flex-col gap-5 px-4 py-5">
            <div className="flex shrink-0 items-center gap-3 px-1 pr-10 lg:pr-1">
                <BrandMark />
                <div className="min-w-0">
                    <p className="truncate text-sm font-semibold text-ink">{name}</p>
                    <p className="truncate text-xs text-ink-subtle">
                        {admin ? 'Administration plateforme' : tenant?.organization.name}
                    </p>
                </div>
            </div>

            {!admin && (
                <div className="shrink-0">
                    <EstablishmentSwitcher />
                </div>
            )}

            <nav aria-label="Navigation principale" className="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto">
                {groups.map((group) => (
                    <div key={group.title ?? 'accueil'} className="flex flex-col gap-1">
                        {group.title && (
                            <p className="px-3 pb-1 text-[11px] font-semibold tracking-wide text-ink-subtle uppercase">
                                {group.title}
                            </p>
                        )}
                        {group.items.map((item) => {
                            const active = isCurrent(url, item.href);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    className={cx(
                                        'flex items-center gap-3 rounded-control px-3 py-2 text-sm font-medium transition-colors',
                                        active
                                            ? 'bg-primary-soft text-primary'
                                            : 'text-ink-muted hover:bg-surface-muted hover:text-ink',
                                    )}
                                >
                                    <Icon
                                        icon={item.icon}
                                        className={cx('size-4', active ? 'text-primary' : 'text-ink-subtle')}
                                    />
                                    {item.label}
                                </Link>
                            );
                        })}
                    </div>
                ))}
            </nav>

            <div className="shrink-0 border-t border-line pt-4">
                <UserMenu />
            </div>
        </div>
    );
}
