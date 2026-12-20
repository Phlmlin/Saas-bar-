import { Link, usePage } from '@inertiajs/react';
import { LogOut } from 'lucide-react';

import { Icon } from '@/components/ui/Icon';
import { cx } from '@/components/ui/cx';
import { roleLabels } from '@/lib/roles';

function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join('');
}

export function UserMenu({ compact = false }: { compact?: boolean }) {
    const user = usePage().props.auth.user;

    if (!user) {
        return null;
    }

    return (
        <div className="flex items-center gap-3">
            <span
                aria-hidden="true"
                className="flex size-9 shrink-0 items-center justify-center rounded-full bg-surface-muted text-xs font-semibold text-ink-muted"
            >
                {initials(user.name)}
            </span>
            <div className={cx('min-w-0 flex-1', compact && 'hidden sm:block')}>
                <p className="truncate text-sm font-medium text-ink">{user.name}</p>
                <p className="truncate text-xs text-ink-subtle">{roleLabels[user.role]}</p>
            </div>
            <Link
                href="/session"
                method="delete"
                as="button"
                type="button"
                className="flex size-9 shrink-0 items-center justify-center rounded-control text-ink-subtle hover:bg-surface-muted hover:text-ink"
                title="Se déconnecter"
            >
                <Icon icon={LogOut} />
                <span className="sr-only">Se déconnecter</span>
            </Link>
        </div>
    );
}
