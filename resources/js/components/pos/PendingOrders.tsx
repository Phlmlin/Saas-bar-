import { CloudOff, Trash2 } from 'lucide-react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Icon } from '@/components/ui/Icon';
import { usePendingOrders } from '@/hooks/usePendingOrders';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { discard } from '@/lib/offline';

/**
 * The bills taken on this device while the network was down. They are sent on their own; one the
 * server refused stays here with its reason until a staff member removes it.
 */
export function PendingOrders() {
    const pending = usePendingOrders();
    if (pending.length === 0) {
        return null;
    }

    return (
        <Card className="flex flex-col gap-2 border-warning p-4">
            <h2 className="flex items-center gap-2 text-sm font-semibold">
                <Icon icon={CloudOff} className="size-4 text-warning-ink" />
                Commandes gardées sur cet appareil
            </h2>
            <ul className="flex flex-col divide-y divide-line">
                {pending.map((order) => (
                    <li key={order.offline_client_id} className="flex items-center justify-between gap-3 py-2 text-sm">
                        <div className="flex min-w-0 flex-col">
                            <span className="font-medium">
                                {order.table_name ?? 'Comptoir'} ·{' '}
                                {order.lines.reduce((sum, line) => sum + line.quantity, 0)} article(s)
                            </span>
                            <span className="text-ink-subtle tabular-nums">
                                {formatDateTime(order.created_at)} · {formatXaf(order.total_xaf)}
                            </span>
                            {order.error ? (
                                <span className="text-danger-ink">Refusée : {order.error}</span>
                            ) : (
                                <span className="text-warning-ink">En attente du réseau</span>
                            )}
                        </div>
                        {order.error && (
                            <Button
                                variant="ghost"
                                size="sm"
                                icon={Trash2}
                                onClick={() => void discard(order.offline_client_id)}
                            >
                                Retirer
                            </Button>
                        )}
                    </li>
                ))}
            </ul>
        </Card>
    );
}
