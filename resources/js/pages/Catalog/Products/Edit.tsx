import { Head, Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';

import { ProductForm } from '@/components/catalog/ProductForm';
import { Card } from '@/components/ui/Card';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import type { Category, CatalogEstablishment, Product } from '@/types/catalog';

interface Props {
    establishment: CatalogEstablishment;
    categories: Category[];
    product: Product | null;
    stock_units: string[];
}

export default function ProductEdit({ establishment, categories, product, stock_units }: Props) {
    return (
        <>
            <Head title="Modifier le produit" />
            <Link
                href={`/establishments/${establishment.id}/products`}
                className="inline-flex items-center gap-1.5 text-sm text-ink-muted hover:text-ink"
            >
                <Icon icon={ArrowLeft} />
                Catalogue de {establishment.name}
            </Link>
            <PageHeader title={product?.name ?? 'Modifier le produit'} description={establishment.name} />
            <Card className="p-5">
                <ProductForm
                    action={product ? `/products/${product.id}` : `/establishments/${establishment.id}/products`}
                    method={product ? 'put' : 'post'}
                    categories={categories}
                    stockUnits={stock_units}
                    product={product ?? undefined}
                />
            </Card>
        </>
    );
}

ProductEdit.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
