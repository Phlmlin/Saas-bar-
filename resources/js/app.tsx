import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';

import { realtimeEnabled, setUpRealtime } from '@/lib/realtime';

setUpRealtime();

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#4F46E5',
    },
    ...(realtimeEnabled ? { live: echo() } : {}),
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
