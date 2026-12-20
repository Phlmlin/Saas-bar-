import { Form, Head, Link } from '@inertiajs/react';
import { Check, Package, Pencil, Plus, Trash2, X } from 'lucide-react';
import { useState } from 'react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button, ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatXaf } from '@/lib/format';
import type { CatalogEstablishment, Category, Product } from '@/types/catalog';
import { destinationLabels, stockUnitLabels } from '@/types/catalog';

interface Props {
    establishment: CatalogEstablishment;
    categories: Category[];
    products: Product[];
}

export default function CatalogIndex({ establishment, categories, products }: Props) {
    const [selected, setSelected] = useState<number | null>(null);
    const shown = selected === null ? products : products.filter((product) => product.category_id === selected);
    const categoryName = (id: number) => categories.find((category) => category.id === id)?.name ?? '—';

    return (
        <>
            <Head title="Catalogue" />
            <PageHeader
                title="Catalogue"
                description={`Produits et prix de ${establishment.name}.`}
                actions={
                    categories.length > 0 && (
                        <ButtonLink href={`/establishments/${establishment.id}/products/create`} icon={Plus}>
                            Nouveau produit
                        </ButtonLink>
                    )
                }
            />
            <div className="grid items-start gap-6 lg:grid-cols-[16rem_1fr]">
                <Categories
                    establishmentId={establishment.id}
                    categories={categories}
                    products={products}
                    selected={selected}
                    onSelect={setSelected}
                />
                {shown.length === 0 ? (
                    <Card>
                        <EmptyState icon={Package} title="Aucun produit">
                            {categories.length === 0
                                ? 'Créez une première catégorie, puis ajoutez vos produits.'
                                : 'Ajoutez un produit avec le bouton « Nouveau produit ».'}
                        </EmptyState>
                    </Card>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>Produit</Th>
                                <Th>Catégorie</Th>
                                <Th className="text-right">Prix de vente</Th>
                                <Th className="text-right">Coût</Th>
                                <Th className="text-right">Marge</Th>
                                <Th>Destination</Th>
                                <Th className="text-right">Stock</Th>
                                <Th>État</Th>
                                <Th>
                                    <span className="sr-only">Actions</span>
                                </Th>
                            </tr>
                        </thead>
                        <tbody>
                            {shown.map((product) => (
                                <ProductRow
                                    key={product.id}
                                    product={product}
                                    category={categoryName(product.category_id)}
                                />
                            ))}
                        </tbody>
                    </Table>
                )}
            </div>
        </>
    );
}

function ProductRow({ product, category }: { product: Product; category: string }) {
    // A zero threshold means no alert was set for the product.
    const threshold = Number(product.alert_threshold);
    const low = threshold > 0 && Number(product.stock_quantity) <= threshold;
    const unit = stockUnitLabels[product.stock_unit] ?? product.stock_unit;
    const marginXaf = product.sale_price_xaf - product.cost_price_xaf;
    const marginPct = product.sale_price_xaf > 0 ? Math.round((marginXaf * 100) / product.sale_price_xaf) : null;

    return (
        <Tr>
            <Td>
                <span className="font-medium">{product.name}</span>
                <p className="text-xs text-ink-subtle">
                    {unit}
                    {product.pack_size > 1 && <span className="tabular-nums"> · casier de {product.pack_size}</span>}
                    {product.sku && <span className="tabular-nums"> · {product.sku}</span>}
                </p>
            </Td>
            <Td className="text-ink-muted">{category}</Td>
            <Td className="text-right whitespace-nowrap tabular-nums">{formatXaf(product.sale_price_xaf)}</Td>
            <Td className="text-right whitespace-nowrap text-ink-muted tabular-nums">
                {formatXaf(product.cost_price_xaf)}
            </Td>
            <Td className="text-right whitespace-nowrap tabular-nums">
                <span className={cx(marginXaf < 0 && 'text-danger-ink')}>{formatXaf(marginXaf)}</span>
                {marginPct !== null && <span className="ml-1 text-xs text-ink-subtle">({marginPct} %)</span>}
            </Td>
            <Td className="text-ink-muted">{destinationLabels[product.destination]}</Td>
            <Td className="text-right tabular-nums">
                <span className={cx(low && 'text-warning-ink')}>{Number(product.stock_quantity)}</span>
            </Td>
            <Td>
                <Badge tone={product.is_active ? 'success' : 'neutral'}>
                    {product.is_active ? 'En vente' : 'Retiré'}
                </Badge>
            </Td>
            <Td className="text-right">
                <Link
                    href={`/products/${product.id}/edit`}
                    className="inline-flex items-center gap-1 text-sm text-ink-muted hover:text-primary"
                >
                    <Icon icon={Pencil} />
                    <span className="sr-only">Modifier {product.name}</span>
                </Link>
            </Td>
        </Tr>
    );
}

interface CategoriesProps {
    establishmentId: number;
    categories: Category[];
    products: Product[];
    selected: number | null;
    onSelect: (id: number | null) => void;
}

function Categories({ establishmentId, categories, products, selected, onSelect }: CategoriesProps) {
    const [editing, setEditing] = useState<number | null>(null);
    const count = (id: number) => products.filter((product) => product.category_id === id).length;

    return (
        <Card className="flex flex-col">
            <h2 className="border-b border-line px-4 py-3 text-sm font-semibold text-ink">Catégories</h2>
            <ul className="divide-y divide-line">
                <li className="flex">
                    <CategoryButton
                        active={selected === null}
                        onClick={() => onSelect(null)}
                        label="Tous les produits"
                        count={products.length}
                    />
                </li>
                {categories.map((category) =>
                    editing === category.id ? (
                        <li key={category.id} className="px-4 py-3">
                            <RenameCategory category={category} onDone={() => setEditing(null)} />
                        </li>
                    ) : (
                        <li key={category.id} className="group flex items-center">
                            <CategoryButton
                                active={selected === category.id}
                                onClick={() => onSelect(category.id)}
                                label={category.name}
                                count={count(category.id)}
                            />
                            <button
                                type="button"
                                onClick={() => setEditing(category.id)}
                                className="px-2 text-ink-subtle hover:text-ink"
                            >
                                <Icon icon={Pencil} />
                                <span className="sr-only">Renommer {category.name}</span>
                            </button>
                        </li>
                    ),
                )}
            </ul>
            <Form
                action={`/establishments/${establishmentId}/categories`}
                method="post"
                resetOnSuccess
                className="flex flex-col gap-3 border-t border-line p-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Nouvelle catégorie"
                            name="name"
                            placeholder="Bières, Softs, Grillades…"
                            required
                            error={errors.name}
                        />
                        <Button type="submit" variant="secondary" size="sm" icon={Plus} disabled={processing}>
                            Ajouter
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}

function CategoryButton({
    active,
    onClick,
    label,
    count,
}: {
    active: boolean;
    onClick: () => void;
    label: string;
    count: number;
}) {
    return (
        <button
            type="button"
            onClick={onClick}
            aria-pressed={active}
            className={cx(
                'flex flex-1 items-center justify-between gap-2 px-4 py-2.5 text-left text-sm',
                active ? 'bg-primary-soft font-medium text-primary' : 'text-ink hover:bg-surface-muted',
            )}
        >
            <span className="truncate">{label}</span>
            <span className="text-xs text-ink-subtle tabular-nums">{count}</span>
        </button>
    );
}

function RenameCategory({ category, onDone }: { category: Category; onDone: () => void }) {
    return (
        <div className="flex flex-col gap-3">
            <Form action={`/categories/${category.id}`} method="put" onSuccess={onDone} className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Nom"
                            name="name"
                            id={`category-${category.id}-name`}
                            defaultValue={category.name}
                            required
                            error={errors.name}
                        />
                        <Field
                            label="Ordre d'affichage"
                            name="sort_order"
                            id={`category-${category.id}-order`}
                            type="number"
                            min={0}
                            step={1}
                            defaultValue={category.sort_order}
                            error={errors.sort_order}
                            className="tabular-nums"
                        />
                        <div className="flex gap-2">
                            <Button type="submit" size="sm" icon={Check} disabled={processing}>
                                Enregistrer
                            </Button>
                            <Button variant="ghost" size="sm" icon={X} onClick={onDone}>
                                Annuler
                            </Button>
                        </div>
                    </>
                )}
            </Form>
            <Form action={`/categories/${category.id}`} method="delete" onSuccess={onDone}>
                {({ errors, processing }) => (
                    <>
                        <Button
                            type="submit"
                            variant="ghost"
                            size="sm"
                            icon={Trash2}
                            disabled={processing}
                            className="text-danger-ink"
                        >
                            Supprimer la catégorie
                        </Button>
                        {errors.category && <p className="mt-1 text-sm text-danger-ink">{errors.category}</p>}
                    </>
                )}
            </Form>
        </div>
    );
}

CatalogIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
