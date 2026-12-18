import { usePage } from '@inertiajs/react';

/**
 * Whether business actions are enabled. Read-only and suspended organizations keep reading
 * but every button that writes is disabled; the server refuses those writes anyway.
 */
export function useCanWrite(): boolean {
    const { tenant } = usePage().props;
    const status = tenant?.organization.status;

    return status !== 'read_only' && status !== 'suspended';
}
