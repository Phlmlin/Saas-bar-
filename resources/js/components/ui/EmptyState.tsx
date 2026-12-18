import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Icon } from './Icon';

interface Props {
    icon: LucideIcon;
    title: string;
    children?: ReactNode;
}

export function EmptyState({ icon, title, children }: Props) {
    return (
        <div className="flex flex-col items-center gap-3 px-6 py-12 text-center">
            <span className="flex size-10 items-center justify-center rounded-full bg-surface-muted text-ink-subtle">
                <Icon icon={icon} className="size-5" />
            </span>
            <p className="text-sm font-medium text-ink">{title}</p>
            {children && <div className="max-w-sm text-sm text-ink-muted">{children}</div>}
        </div>
    );
}
