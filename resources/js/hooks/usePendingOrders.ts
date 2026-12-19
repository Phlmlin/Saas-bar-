import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { onQueueChange, pendingOrders } from '@/lib/offline';
import type { PendingOrder } from '@/lib/offline';

/** The bills of the signed-in user still waiting for the network, kept up to date. */
export function usePendingOrders(): PendingOrder[] {
    const userId = usePage().props.auth.user?.id;
    const [orders, setOrders] = useState<PendingOrder[]>([]);

    useEffect(() => {
        if (userId === undefined) {
            return;
        }
        const load = () =>
            void pendingOrders(userId)
                .then(setOrders)
                .catch(() => setOrders([]));
        load();
        return onQueueChange(load);
    }, [userId]);

    return orders;
}

/** Whether the browser believes it is connected, kept up to date. */
export function useOnline(): boolean {
    const [online, setOnline] = useState(true);

    useEffect(() => {
        const update = () => setOnline(navigator.onLine);
        update();
        window.addEventListener('online', update);
        window.addEventListener('offline', update);
        return () => {
            window.removeEventListener('online', update);
            window.removeEventListener('offline', update);
        };
    }, []);

    return online;
}
