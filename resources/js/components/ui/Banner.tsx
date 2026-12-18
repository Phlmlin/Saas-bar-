import { CircleAlert, CircleCheck, Info, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

import type { Tone } from './Badge';
import { cx } from './cx';
import { Icon } from './Icon';

const styles: Record<Tone, string> = {
    primary: 'border-primary/30 bg-primary-soft text-ink',
    success: 'border-success/30 bg-success-soft text-ink',
    warning: 'border-warning/40 bg-warning-soft text-ink',
    danger: 'border-danger/30 bg-danger-soft text-ink',
    neutral: 'border-line bg-neutral-soft text-ink',
};

const icons = {
    primary: { icon: Info, className: 'text-primary' },
    success: { icon: CircleCheck, className: 'text-success' },
    warning: { icon: TriangleAlert, className: 'text-warning-ink' },
    danger: { icon: CircleAlert, className: 'text-danger' },
    neutral: { icon: Info, className: 'text-neutral' },
};

interface Props {
    tone: Tone;
    title?: string;
    children?: ReactNode;
    action?: ReactNode;
    className?: string;
}

export function Banner({ tone, title, children, action, className }: Props) {
    const { icon, className: iconClass } = icons[tone];

    return (
        <div
            role={tone === 'danger' || tone === 'warning' ? 'alert' : 'status'}
            className={cx('flex items-start gap-3 rounded-card border px-4 py-3 text-sm', styles[tone], className)}
        >
            <Icon icon={icon} className={cx('mt-0.5 size-4', iconClass)} />
            <div className="flex-1">
                {title && <p className="font-medium">{title}</p>}
                {children && <div className={cx(title && 'mt-0.5', 'text-ink-muted')}>{children}</div>}
            </div>
            {action}
        </div>
    );
}
