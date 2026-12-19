import { Form, Head } from '@inertiajs/react';
import { PackagePlus } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { BackToStock } from '@/components/stock/BackToStock';
import { ProductSelect } from '@/components/stock/ProductSelect';
import { unitName } from '@/components/stock/stockLevel';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatQuantity } from '@/lib/format';
import type { CatalogEstablishment, Product } from '@/types/catalog';

interface Props {
    establishment: CatalogEstablishment;
    products: Product[];
}

/** Goods are often delivered by the case: cases and loose units add up, server-side too. */
export default function StockPurchase({ establishment, products }: Props) {
    const [productId, setProductId] = useState('');
    const [packs, setPacks] = useState('');
    const [units, setUnits] = useState('');
    const product = products.find((candidate) => String(candidate.id) === productId);
    const packSize = product?.pack_size ?? 1;
    // A product sold by the glass is stocked in glasses: each bottle received counts its doses.
    const doses = product?.doses_per_unit ?? 1;
    const perPack = packSize * doses;
    const total = (Number(packs) || 0) * perPack + (Number(units) || 0);
    const packLabel =
        doses > 1
            ? packSize > 1
                ? `Casiers de ${packSize} bouteilles (${perPack} verres)`
                : `Bouteilles de ${doses} verres`
            : `Casiers de ${packSize}`;

    return (
        <>
            <Head title="Entrée de stock" />
            <BackToStock establishment={establishment} />
            <PageHeader title="Entrée de stock" description={`Marchandise reçue à ${establishment.name}.`} />
            <Card className="p-5">
                <Form
                    action={`/establishments/${establishment.id}/purchases`}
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
                            {perPack > 1 && (
                                <Field
                                    label={packLabel}
                                    name="packs"
                                    type="number"
                                    inputMode="numeric"
                                    min={0}
                                    step={1}
                                    value={packs}
                                    onChange={(event) => setPacks(event.target.value)}
                                    error={errors.packs}
                                    className="tabular-nums"
                                />
                            )}
                            <Field
                                label={
                                    perPack > 1
                                        ? doses > 1
                                            ? 'Verres à l’unité'
                                            : 'Unités à l’unité'
                                        : 'Quantité reçue'
                                }
                                name="units"
                                type="number"
                                inputMode="decimal"
                                min={0}
                                step="0.01"
                                value={units}
                                onChange={(event) => setUnits(event.target.value)}
                                error={errors.units}
                                className="tabular-nums"
                            />
                            <div className="sm:col-span-2">
                                <Field
                                    label="Note"
                                    name="reason"
                                    placeholder="Fournisseur, numéro de bon de livraison…"
                                    error={errors.reason}
                                />
                            </div>
                            <div className="flex flex-wrap items-center justify-between gap-3 sm:col-span-2">
                                <p className="text-sm text-ink-muted">
                                    {product && total > 0 ? (
                                        <>
                                            Total reçu :{' '}
                                            <span className="font-medium text-ink tabular-nums">
                                                {formatQuantity(total)} {unitName(product.stock_unit, total)}
                                            </span>
                                        </>
                                    ) : (
                                        'Saisissez la quantité reçue.'
                                    )}
                                </p>
                                <Button type="submit" icon={PackagePlus} disabled={processing}>
                                    Enregistrer l'entrée
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

StockPurchase.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
