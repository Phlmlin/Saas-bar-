import { Link } from '@inertiajs/react';
import type { LucideIcon } from 'lucide-react';
import type { ButtonHTMLAttributes, ReactNode } from 'react';

import { cx } from './cx';
import { Icon } from './Icon';

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger';
type Size = 'sm' | 'md' | 'touch';

const variants: Record<Variant, string> = {
    primary: 'bg-primary text-primary-ink hover:bg-primary-hover',
    secondary: 'border border-line-strong bg-surface text-ink hover:bg-surface-muted',
    ghost: 'text-ink-muted hover:bg-surface-muted hover:text-ink',
    danger: 'bg-danger text-white hover:bg-danger-ink',
};

const sizes: Record<Size, string> = {
    sm: 'h-8 gap-1.5 px-3 text-sm',
    md: 'h-10 gap-2 px-4 text-sm',
    touch: 'h-touch gap-2 px-5 text-base',
};

interface StyleProps {
    variant?: Variant;
    size?: Size;
    icon?: LucideIcon;
    children?: ReactNode;
}

/** Button styling for an element that can't be one of the components below, such as an external link. */
export function buttonClasses(variant: Variant = 'primary', size: Size = 'md', className?: string) {
    return cx(
        'inline-flex items-center justify-center rounded-control font-medium transition-colors',
        'disabled:pointer-events-none disabled:opacity-50',
        variants[variant],
        sizes[size],
        className,
    );
}

export function Button({
    variant = 'primary',
    size = 'md',
    icon,
    children,
    className,
    type = 'button',
    ...props
}: StyleProps & ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button type={type} className={buttonClasses(variant, size, className)} {...props}>
            {icon && <Icon icon={icon} />}
            {children}
        </button>
    );
}

/** A link styled as a button, for navigation such as "Ajouter". */
export function ButtonLink({
    variant = 'primary',
    size = 'md',
    icon,
    children,
    className,
    href,
}: StyleProps & { href: string; className?: string }) {
    return (
        <Link href={href} className={buttonClasses(variant, size, className)}>
            {icon && <Icon icon={icon} />}
            {children}
        </Link>
    );
}
