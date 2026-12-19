import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import { cx } from '@/components/ui/cx';
import { useOnline, usePendingOrders } from '@/hooks/usePendingOrders';
import { keepFlushing } from '@/lib/offline';

/**
 * Permanent network indicator of the floor screens, with the bills waiting to be sent. It also
 * sends them again as soon as the network is back.
 */
export function NetworkStatus() {
    const online = useOnline();
    const userId = usePage().props.auth.user?.id;
    const pending = usePendingOrders();
    const waiting = pending.filter((order) => order.error === null).length;
    const refused = pending.length - waiting;

    useEffect(() => {
        if (userId === undefined) {
            return;
        }
        return keepFlushing(userId, () => router.reload());
    }, [userId]);

    const waitingLabel = `${waiting} commande${waiting > 1 ? 's' : ''} en attente`;
    const [label, tone] = !online
        ? [waiting > 0 ? `Hors-ligne — ${waitingLabel}` : 'Hors-ligne', 'warning']
        : refused > 0
          ? [`${refused} commande${refused > 1 ? 's' : ''} refusée${refused > 1 ? 's' : ''}`, 'danger']
          : waiting > 0
            ? [`Synchronisation — ${waitingLabel}`, 'warning']
            : ['En ligne', 'success'];

    return (
        <span
            role="status"
            className={cx(
                'inline-flex items-center gap-2 rounded-full px-3 py-1 text-sm font-medium',
                tone === 'success' && 'bg-success-soft text-success-ink',
                tone === 'warning' && 'bg-warning-soft text-warning-ink',
                tone === 'danger' && 'bg-danger-soft text-danger-ink',
            )}
        >
            <span
                aria-hidden="true"
                className={cx(
                    'size-2 rounded-full',
                    tone === 'success' && 'bg-success',
                    tone === 'warning' && 'bg-warning',
                    tone === 'danger' && 'bg-danger',
                )}
            />
            {label}
        </span>
    );
}
