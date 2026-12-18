import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: ReactNode;
    actions?: ReactNode;
}

export function PageHeader({ title, description, actions }: Props) {
    return (
        <header className="flex flex-wrap items-end justify-between gap-4">
            <div className="flex flex-col gap-1">
                <h1 className="text-xl font-semibold tracking-tight text-ink">{title}</h1>
                {description && <p className="text-sm text-ink-muted">{description}</p>}
            </div>
            {actions && <div className="flex items-center gap-2">{actions}</div>}
        </header>
    );
}
