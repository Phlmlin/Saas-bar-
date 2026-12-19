import { Form, Head } from '@inertiajs/react';
import { ClipboardCheck } from 'lucide-react';
import type { ReactNode } from 'react';

import { BackToStock } from '@/components/stock/BackToStock';
import { unitName } from '@/components/stock/stockLevel';
import { Banner } from '@/components/ui/Banner';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import type { CatalogEstablishment, Category } from '@/types/catalog';
import type { CountSheetLine } from '@/types/stock';

interface Props {
    establishment: CatalogEstablishment;
    categories: Category[];
    products: CountSheetLine[];
}

/**
 * A blind count: the sheet never shows the theoretical stock. The server works out each gap and
 * records an adjustment only where the count differs. A blank line was not counted.
 */
export default function StockInventory({ establishment, categories, products }: Props) {
    const sections = categories
        .map((category) => ({
            category,
            lines: products
                .map((product, index) => ({ product, index }))
                .filter(({ product }) => product.category_id === category.id),
        }))
        .filter(({ lines }) => lines.length > 0);

    return (
        <>
            <Head title="Inventaire" />
            <BackToStock establishment={establishment} />
            <PageHeader
                title="Inventaire physique"
                description={`Comptez ce qui est réellement présent à ${establishment.name}, en unités de stock.`}
            />
            <Form
                action={`/establishments/${establishment.id}/inventories`}
                method="post"
                className="flex flex-col gap-6"
            >
                {({ errors, processing }) => (
                    <>
                        {errors.counts && <Banner tone="danger">{errors.counts}</Banner>}
                        {sections.map(({ category, lines }) => (
                            <section key={category.id} className="flex flex-col gap-2">
                                <h2 className="text-sm font-semibold text-ink">{category.name}</h2>
                                <Table>
                                    <thead>
                                        <tr>
                                            <Th>Produit</Th>
                                            <Th className="w-48 text-right">Quantité comptée</Th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {lines.map(({ product, index }) => {
                                            const error =
                                                errors[`counts.${index}.counted_quantity`] ??
                                                errors[`counts.${index}.product_id`];
                                            const unit = unitName(product.stock_unit, 2);
                                            return (
                                                <Tr key={product.id}>
                                                    <Td>
                                                        <label
                                                            htmlFor={`count-${product.id}`}
                                                            className="font-medium text-ink"
                                                        >
                                                            {product.name}
                                                        </label>
                                                        <p className="text-xs text-ink-subtle">en {unit}</p>
                                                        {error && <p className="text-sm text-danger-ink">{error}</p>}
                                                    </Td>
                                                    <Td className="text-right">
                                                        <input
                                                            type="hidden"
                                                            name={`counts[${index}][product_id]`}
                                                            value={product.id}
                                                        />
                                                        <input
                                                            id={`count-${product.id}`}
                                                            name={`counts[${index}][counted_quantity]`}
                                                            type="number"
                                                            inputMode="decimal"
                                                            min={0}
                                                            step="0.01"
                                                            aria-invalid={error ? true : undefined}
                                                            className="h-10 w-32 rounded-control border border-line-strong bg-surface px-3 text-right text-sm text-ink tabular-nums focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
                                                        />
                                                    </Td>
                                                </Tr>
                                            );
                                        })}
                                    </tbody>
                                </Table>
                            </section>
                        ))}
                        <Card className="flex flex-wrap items-end gap-4 p-5">
                            <div className="min-w-64 flex-1">
                                <Field
                                    label="Motif"
                                    name="reason"
                                    required
                                    defaultValue="Inventaire physique"
                                    error={errors.reason}
                                />
                            </div>
                            <Button type="submit" icon={ClipboardCheck} disabled={processing}>
                                Valider l'inventaire
                            </Button>
                        </Card>
                    </>
                )}
            </Form>
        </>
    );
}

StockInventory.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
