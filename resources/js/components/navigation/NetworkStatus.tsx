import { useEffect, useState } from 'react';

import { cx } from '@/components/ui/cx';

/**
 * Permanent network indicator of the floor screens. Pending offline orders will be counted
 * here once the offline mode exists.
 */
export function NetworkStatus() {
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

    return (
        <span
            role="status"
            className={cx(
                'inline-flex items-center gap-2 rounded-full px-3 py-1 text-sm font-medium',
                online ? 'bg-success-soft text-success-ink' : 'bg-warning-soft text-warning-ink',
            )}
        >
            <span aria-hidden="true" className={cx('size-2 rounded-full', online ? 'bg-success' : 'bg-warning')} />
            {online ? 'En ligne' : 'Hors-ligne'}
        </span>
    );
}
