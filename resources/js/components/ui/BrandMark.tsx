import { cx } from './cx';

/** The product mark: a plain vector glyph, no gradient. */
export function BrandMark({ className }: { className?: string }) {
    return (
        <span
            aria-hidden="true"
            className={cx(
                'flex size-8 items-center justify-center rounded-control bg-primary text-primary-ink',
                className,
            )}
        >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.75} className="size-4.5">
                <path d="M4 20h16M6 20V10l6-5 6 5v10" strokeLinecap="round" strokeLinejoin="round" />
                <path d="M10 20v-5h4v5" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
        </span>
    );
}
