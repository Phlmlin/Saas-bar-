import { configureEcho } from '@laravel/echo-react';

/**
 * Live updates run through Reverb once its key is set in `.env`. Without it the screens that
 * need fresh data fall back to polling, so a bar without the WebSocket server still works.
 */
export const realtimeEnabled = typeof window !== 'undefined' && Boolean(import.meta.env.VITE_REVERB_APP_KEY);

export function setUpRealtime(): void {
    if (realtimeEnabled) {
        configureEcho({ broadcaster: 'reverb', namespace: false });
    }
}
