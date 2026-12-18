import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';

import { Icon } from '@/components/ui/Icon';
import type { CatalogEstablishment } from '@/types/catalog';

export function BackToStock({ establishment }: { establishment: CatalogEstablishment }) {
    return (
        <Link
            href={`/establishments/${establishment.id}/stock-movements`}
            className="inline-flex items-center gap-1.5 text-sm text-ink-muted hover:text-ink"
        >
            <Icon icon={ArrowLeft} />
            Stocks de {establishment.name}
        </Link>
    );
}
