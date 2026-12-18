import type { LucideIcon, LucideProps } from 'lucide-react';

interface Props extends Omit<LucideProps, 'ref'> {
    icon: LucideIcon;
}

/** Every icon of the app goes through here so the stroke stays uniform. */
export function Icon({ icon: Glyph, className = 'size-4', ...props }: Props) {
    return <Glyph aria-hidden="true" strokeWidth={1.75} className={`shrink-0 ${className}`} {...props} />;
}
