import { usePage } from '@inertiajs/react';
import { Menu, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';

import { Sidebar } from '@/components/navigation/Sidebar';
import { SubscriptionBanner } from '@/components/navigation/SubscriptionBanner';
import { Banner } from '@/components/ui/Banner';
import { BrandMark } from '@/components/ui/BrandMark';
import { Icon } from '@/components/ui/Icon';

/** The light back-office frame shared by the owner, the manager and the platform admin. */
export function AppShell({ children, admin = false }: { children: ReactNode; admin?: boolean }) {
    const { name, status } = usePage().props;
    const url = usePage().url;
    const [open, setOpen] = useState(false);

    useEffect(() => setOpen(false), [url]);

    return (
        <div data-theme="pilotage" className="min-h-screen bg-canvas text-ink">
            <aside className="fixed inset-y-0 left-0 hidden w-64 border-r border-line bg-surface lg:block">
                <Sidebar admin={admin} />
            </aside>

            <header className="sticky top-0 z-20 flex h-14 items-center justify-between border-b border-line bg-surface px-4 lg:hidden">
                <div className="flex items-center gap-2">
                    <BrandMark className="size-7" />
                    <span className="text-sm font-semibold">{name}</span>
                </div>
                <button
                    type="button"
                    onClick={() => setOpen(true)}
                    className="flex size-10 items-center justify-center rounded-control text-ink-muted hover:bg-surface-muted"
                >
                    <Icon icon={Menu} className="size-5" />
                    <span className="sr-only">Ouvrir le menu</span>
                </button>
            </header>

            {open && (
                <div className="fixed inset-0 z-30 lg:hidden" role="dialog" aria-modal="true" aria-label="Menu">
                    <div className="absolute inset-0 bg-ink/40" onClick={() => setOpen(false)} />
                    <aside className="absolute inset-y-0 left-0 flex w-72 max-w-[85vw] flex-col overflow-hidden bg-surface shadow-xl">
                        <button
                            type="button"
                            onClick={() => setOpen(false)}
                            className="absolute top-4 right-3 z-10 flex size-9 items-center justify-center rounded-control text-ink-subtle hover:bg-surface-muted"
                        >
                            <Icon icon={X} className="size-5" />
                            <span className="sr-only">Fermer le menu</span>
                        </button>
                        <Sidebar admin={admin} />
                    </aside>
                </div>
            )}

            <div className="lg:pl-64">
                <main className="mx-auto flex max-w-7xl flex-col gap-6 px-4 py-6 sm:px-6 lg:px-8 lg:py-8">
                    {!admin && <SubscriptionBanner />}
                    {status && <Banner tone="success">{status}</Banner>}
                    {children}
                </main>
            </div>
        </div>
    );
}
