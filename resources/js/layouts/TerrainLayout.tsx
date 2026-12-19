import { usePage } from '@inertiajs/react';
import { Store } from 'lucide-react';
import type { ReactNode } from 'react';

import { NetworkStatus } from '@/components/navigation/NetworkStatus';
import { SubscriptionBanner } from '@/components/navigation/SubscriptionBanner';
import { UserMenu } from '@/components/navigation/UserMenu';
import { Banner } from '@/components/ui/Banner';
import { BrandMark } from '@/components/ui/BrandMark';
import { Icon } from '@/components/ui/Icon';

/** The dark, high-contrast frame of the floor screens (till, bar, kitchen). */
export default function TerrainLayout({ children }: { children: ReactNode }) {
    const { tenant, status } = usePage().props;
    const site = tenant?.establishments.find((site) => site.id === tenant.current_establishment_id);

    return (
        <div data-theme="terrain" className="flex min-h-screen flex-col bg-canvas text-ink">
            <header className="flex h-16 items-center justify-between gap-4 border-b border-line bg-surface px-4">
                <div className="flex min-w-0 items-center gap-3">
                    <BrandMark />
                    {site && (
                        <span className="flex min-w-0 items-center gap-2 text-base font-medium">
                            <Icon icon={Store} className="size-5 text-ink-subtle" />
                            <span className="truncate">{site.name}</span>
                        </span>
                    )}
                </div>
                <div className="flex items-center gap-4">
                    <NetworkStatus />
                    <UserMenu compact />
                </div>
            </header>
            <main className="flex flex-1 flex-col gap-4 p-4">
                <SubscriptionBanner />
                {status && <Banner tone="success">{status}</Banner>}
                {children}
            </main>
        </div>
    );
}
