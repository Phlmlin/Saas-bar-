import { Form, Head } from '@inertiajs/react';
import { PackageMinus } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { BackToStock } from '@/components/stock/BackToStock';
import { ProductSelect } from '@/components/stock/ProductSelect';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import type { CatalogEstablishment, Product } from '@/types/catalog';

interface Props {
    establishment: CatalogEstablishment;
    products: Product[];
}

/** A loss always carries its reason, and never takes the stock below zero. */
export default function StockLoss({ establishment, products }: Props) {
    const [productId, setProductId] = useState('');

    return (
        <>
            <Head title="Perte ou casse" />
            <BackToStock establishment={establishment} />
            <PageHeader
                title="Perte ou casse"
                description={`Sortie de stock sans vente à ${establishment.name} : casse, produit périmé, vol constaté.`}
            />
            <Card className="p-5">
                <Form
                    action={`/establishments/${establishment.id}/losses`}
                    method="post"
                    className="grid gap-4 sm:grid-cols-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="sm:col-span-2">
                                <ProductSelect
                                    products={products}
                                    value={productId}
                                    onChange={setProductId}
                                    error={errors.product_id}
                                />
                            </div>
                            <Field
                                label="Quantité perdue"
                                name="quantity"
                                type="number"
                                inputMode="decimal"
                                min={0.01}
                                step="0.01"
                                required
                                error={errors.quantity}
                                className="tabular-nums"
                            />
                            <Field
                                label="Motif"
                                name="reason"
                                required
                                placeholder="Bouteille cassée au service…"
                                error={errors.reason}
                            />
                            <div className="flex justify-end sm:col-span-2">
                                <Button type="submit" variant="danger" icon={PackageMinus} disabled={processing}>
                                    Enregistrer la perte
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

StockLoss.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
