import type { ReactNode } from 'react';

import { Card } from './Card';

export function DetailList({ items }: { items: { label: string; value: ReactNode }[] }) {
    return (
        <Card>
            <dl className="divide-y divide-line">
                {items.map(({ label, value }) => (
                    <div key={label} className="grid gap-1 px-5 py-3 sm:grid-cols-3 sm:gap-4">
                        <dt className="text-sm text-ink-muted">{label}</dt>
                        <dd className="text-sm text-ink sm:col-span-2">{value ?? '—'}</dd>
                    </div>
                ))}
            </dl>
        </Card>
    );
}
