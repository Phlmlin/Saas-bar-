import type { InputHTMLAttributes, ReactNode } from 'react';

import { cx } from './cx';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
    hint?: ReactNode;
}

/** A labelled text input with its validation message, wired for screen readers. */
export function Field({ label, name, error, hint, id = name, className, ...props }: Props) {
    const describedBy = error ? `${id}-error` : hint ? `${id}-hint` : undefined;

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-sm font-medium text-ink">
                {label}
            </label>
            <input
                id={id}
                name={name}
                aria-invalid={error ? true : undefined}
                aria-describedby={describedBy}
                className={cx(
                    'h-10 rounded-control border bg-surface px-3 text-sm text-ink placeholder:text-ink-subtle',
                    'focus:border-primary focus:outline-none focus:ring-2 focus:ring-primary/20',
                    error ? 'border-danger' : 'border-line-strong',
                    className,
                )}
                {...props}
            />
            {error ? (
                <p id={`${id}-error`} className="text-sm text-danger-ink">
                    {error}
                </p>
            ) : (
                hint && (
                    <p id={`${id}-hint`} className="text-sm text-ink-subtle">
                        {hint}
                    </p>
                )
            )}
        </div>
    );
}
