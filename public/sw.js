// Offline cache of the floor screens. Built assets are kept once fetched; the till and the floor
// plan are fetched from the network first, and their last copy is shown when it is down. Bills
// taken offline are kept in IndexedDB by the page itself, not here.
const ASSETS = 'saas-bar-assets-v1';
const PAGES = 'saas-bar-pages-v1';
const OFFLINE_PAGES = ['/pos', '/terrain'];

self.addEventListener('install', () => self.skipWaiting());

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) =>
                Promise.all(keys.filter((key) => key !== ASSETS && key !== PAGES).map((key) => caches.delete(key))),
            )
            .then(() => self.clients.claim()),
    );
});

// Signed out: the copies of the pages belong to the previous user.
self.addEventListener('message', (event) => {
    if (event.data === 'forget-pages') {
        event.waitUntil(caches.delete(PAGES));
    }
});

self.addEventListener('fetch', (event) => {
    const request = event.request;
    const url = new URL(request.url);
    if (request.method !== 'GET' || url.origin !== self.location.origin) {
        return;
    }

    if (url.pathname.startsWith('/build/')) {
        event.respondWith(
            caches.open(ASSETS).then(async (cache) => {
                const cached = await cache.match(request);
                if (cached) {
                    return cached;
                }
                const response = await fetch(request);
                if (response.ok) {
                    cache.put(request, response.clone());
                }
                return response;
            }),
        );
        return;
    }

    if (request.mode === 'navigate' && OFFLINE_PAGES.includes(url.pathname)) {
        event.respondWith(
            caches.open(PAGES).then(async (cache) => {
                try {
                    const response = await fetch(request);
                    if (response.ok && !response.redirected) {
                        cache.put(url.pathname, response.clone());
                    }
                    return response;
                } catch (error) {
                    const cached = await cache.match(url.pathname);
                    if (cached) {
                        return cached;
                    }
                    throw error;
                }
            }),
        );
    }
});
