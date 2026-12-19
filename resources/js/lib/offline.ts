/**
 * Offline mode of the till: a bill opened while the network is down waits in IndexedDB and is
 * sent again as soon as it is back. Each bill keeps the `offline_client_id` it was given here, and
 * the server records a key only once, so a bill sent twice is still sold once. Rounds added to a
 * bill and payments need the network: they read the bill as the server holds it.
 */

const DATABASE = 'saas-bar-offline';
const STORE = 'pending-orders';
const CHANGED = 'offline-queue-changed';
const RETRY_MS = 20_000;

export interface PendingOrder {
    offline_client_id: string;
    user_id: number;
    establishment_id: number;
    table_id: number | null;
    table_name: string | null;
    lines: { product_id: number; quantity: number }[];
    total_xaf: number;
    created_at: string;
    /** Set when the server refused the bill (till closed, product withdrawn…): it is not retried. */
    error: string | null;
}

/** A version 4 UUID. `crypto.randomUUID` only exists on HTTPS, and tills often run on plain HTTP. */
export function uuid(): string {
    const bytes = crypto.getRandomValues(new Uint8Array(16));
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    const hex = [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('');
    return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

function open(): Promise<IDBDatabase> {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open(DATABASE, 1);
        request.onupgradeneeded = () => {
            request.result.createObjectStore(STORE, { keyPath: 'offline_client_id' });
        };
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });
}

async function run<T>(mode: IDBTransactionMode, work: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
    const database = await open();
    try {
        return await new Promise<T>((resolve, reject) => {
            const transaction = database.transaction(STORE, mode);
            const request = work(transaction.objectStore(STORE));
            transaction.oncomplete = () => resolve(request.result);
            transaction.onerror = () => reject(transaction.error);
        });
    } finally {
        database.close();
    }
}

function changed() {
    window.dispatchEvent(new Event(CHANGED));
}

export async function pendingOrders(userId: number): Promise<PendingOrder[]> {
    if (typeof indexedDB === 'undefined') {
        return [];
    }
    const all = await run('readonly', (store) => store.getAll() as IDBRequest<PendingOrder[]>);
    return all.filter((order) => order.user_id === userId).sort((a, b) => a.created_at.localeCompare(b.created_at));
}

export async function enqueue(order: PendingOrder): Promise<void> {
    await run('readwrite', (store) => store.put(order));
    changed();
}

export async function discard(offlineClientId: string): Promise<void> {
    await run('readwrite', (store) => store.delete(offlineClientId));
    changed();
}

/** Calls `listener` whenever this page changes the queue. */
export function onQueueChange(listener: () => void): () => void {
    window.addEventListener(CHANGED, listener);
    return () => window.removeEventListener(CHANGED, listener);
}

function xsrfToken(): string | null {
    const cookie = document.cookie.split('; ').find((entry) => entry.startsWith('XSRF-TOKEN='));
    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : null;
}

type Outcome = 'sent' | 'refused' | 'unreachable';

async function send(order: PendingOrder): Promise<{ outcome: Outcome; error?: string }> {
    let response: Response;
    try {
        response = await fetch(`/establishments/${order.establishment_id}/orders`, {
            method: 'POST',
            credentials: 'same-origin',
            redirect: 'manual',
            headers: {
                'Content-Type': 'application/json',
                Accept: 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                ...(xsrfToken() ? { 'X-XSRF-TOKEN': xsrfToken() as string } : {}),
            },
            body: JSON.stringify({
                offline_client_id: order.offline_client_id,
                table_id: order.table_id,
                lines: order.lines,
            }),
        });
    } catch {
        return { outcome: 'unreachable' };
    }

    // The server answers a recorded bill with a redirect to the till.
    if (response.type === 'opaqueredirect' || response.ok) {
        return { outcome: 'sent' };
    }
    if (response.status === 422) {
        const body = (await response.json().catch(() => null)) as { errors?: Record<string, string | string[]> } | null;
        const first = body?.errors ? Object.values(body.errors)[0] : undefined;
        const error = Array.isArray(first) ? first[0] : first;
        return { outcome: 'refused', error: error ?? 'Commande refusée par le serveur.' };
    }
    // Signed out, session expired or server down: try again later, nothing is lost.
    return { outcome: 'unreachable' };
}

let flushing = false;

/** Sends the waiting bills of `userId`, oldest first. Returns how many the server recorded. */
export async function flush(userId: number): Promise<number> {
    if (flushing || !navigator.onLine) {
        return 0;
    }
    flushing = true;
    let sent = 0;
    try {
        for (const order of await pendingOrders(userId)) {
            if (order.error) {
                continue;
            }
            const result = await send(order);
            if (result.outcome === 'unreachable') {
                break;
            }
            if (result.outcome === 'sent') {
                await run('readwrite', (store) => store.delete(order.offline_client_id));
                sent += 1;
            } else {
                await run('readwrite', (store) => store.put({ ...order, error: result.error ?? null }));
            }
            changed();
        }
    } finally {
        flushing = false;
    }
    return sent;
}

/** Retries the queue when the network comes back, and every 20 s while bills are waiting. */
export function keepFlushing(userId: number, onSent: () => void): () => void {
    const attempt = () => {
        void flush(userId).then((sent) => {
            if (sent > 0) {
                onSent();
            }
        });
    };
    attempt();
    window.addEventListener('online', attempt);
    const timer = window.setInterval(attempt, RETRY_MS);
    return () => {
        window.removeEventListener('online', attempt);
        window.clearInterval(timer);
    };
}

/**
 * Keeps the till and the floor plan readable offline. Browsers only allow a service worker on
 * HTTPS or localhost: on a plain HTTP network, bills are still queued, but a page closed offline
 * cannot be reopened until the network is back.
 */
export function registerServiceWorker(): void {
    if (
        import.meta.env.DEV ||
        typeof window === 'undefined' ||
        !('serviceWorker' in navigator) ||
        !window.isSecureContext
    ) {
        return;
    }
    void navigator.serviceWorker.register('/sw.js').catch(() => undefined);

    // The cached pages carry the signed-in user's data: drop them once nobody is signed in.
    document.addEventListener('inertia:navigate', (event) => {
        const page = (event as CustomEvent<{ page: { props: { auth?: { user: unknown } } } }>).detail.page;
        if (!page.props.auth?.user) {
            navigator.serviceWorker.controller?.postMessage('forget-pages');
        }
    });
}
