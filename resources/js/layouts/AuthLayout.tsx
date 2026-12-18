import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { BrandMark } from '@/components/ui/BrandMark';

export default function AuthLayout({ children }: { children: ReactNode }) {
    const { name } = usePage().props;

    return (
        <div data-theme="pilotage" className="flex min-h-screen flex-col bg-canvas text-ink">
            <main className="flex flex-1 items-center justify-center px-4 py-12">
                <div className="flex w-full max-w-sm flex-col gap-8">
                    <div className="flex items-center gap-3">
                        <BrandMark className="size-10" />
                        <div>
                            <p className="text-base font-semibold">{name}</p>
                            <p className="text-sm text-ink-subtle">Gestion de bars et restaurants</p>
                        </div>
                    </div>
                    {children}
                </div>
            </main>
            <footer className="px-4 py-6 text-center text-xs text-ink-subtle">Digital Green</footer>
        </div>
    );
}
