import type { ReactNode } from 'react';

import { cx } from './cx';

export type Tone = 'primary' | 'success' | 'warning' | 'danger' | 'neutral';

const tones: Record<Tone, string> = {
    primary: 'bg-primary-soft text-primary',
    success: 'bg-success-soft text-success-ink',
    warning: 'bg-warning-soft text-warning-ink',
    danger: 'bg-danger-soft text-danger-ink',
    neutral: 'bg-neutral-soft text-neutral-ink',
};

const dots: Record<Tone, string> = {
    primary: 'bg-primary',
    success: 'bg-success',
    warning: 'bg-warning',
    danger: 'bg-danger',
    neutral: 'bg-neutral',
};

export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span
            className={cx(
                'inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-medium whitespace-nowrap',
                tones[tone],
            )}
        >
            <span aria-hidden="true" className={cx('size-1.5 rounded-full', dots[tone])} />
            {children}
        </span>
    );
}
