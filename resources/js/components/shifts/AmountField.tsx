import type { InputHTMLAttributes } from 'react';

import { cx } from '@/components/ui/cx';

interface Props extends Omit<InputHTMLAttributes<HTMLInputElement>, 'type'> {
    label: string;
    name: string;
    error?: string;
}

/** A wide touch input for a whole FCFA amount, as the till screens need. */
export function AmountField({ label, name, error, id = name, className, ...props }: Props) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-base font-medium text-ink">
                {label}
            </label>
            <div className="relative">
                <input
                    id={id}
                    name={name}
                    type="number"
                    inputMode="numeric"
                    min={0}
                    step={1}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? `${id}-error` : undefined}
                    className={cx(
                        'h-touch-lg w-full rounded-control border bg-surface pr-20 pl-4 text-2xl text-ink tabular-nums',
                        'focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none',
                        error ? 'border-danger' : 'border-line-strong',
                        className,
                    )}
                    {...props}
                />
                <span className="pointer-events-none absolute inset-y-0 right-4 flex items-center text-base text-ink-subtle">
                    FCFA
                </span>
            </div>
            {error && (
                <p id={`${id}-error`} className="text-sm text-danger-ink">
                    {error}
                </p>
            )}
        </div>
    );
}
