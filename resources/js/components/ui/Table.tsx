import type { HTMLAttributes, ReactNode, TdHTMLAttributes, ThHTMLAttributes } from 'react';

import { Card } from './Card';
import { cx } from './cx';

export function Table({ children }: { children: ReactNode }) {
    return (
        <Card className="overflow-x-auto">
            <table className="w-full text-left text-sm">{children}</table>
        </Card>
    );
}

export function Th({ className, ...props }: ThHTMLAttributes<HTMLTableCellElement>) {
    return (
        <th
            scope="col"
            className={cx(
                'border-b border-line bg-surface-muted px-4 py-2.5 text-xs font-medium text-ink-muted',
                className,
            )}
            {...props}
        />
    );
}

export function Td({ className, ...props }: TdHTMLAttributes<HTMLTableCellElement>) {
    return <td className={cx('border-b border-line px-4 py-3 text-ink', className)} {...props} />;
}

export function Tr(props: HTMLAttributes<HTMLTableRowElement>) {
    return <tr className="last:[&>td]:border-b-0" {...props} />;
}
