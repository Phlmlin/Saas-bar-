import { Head } from '@inertiajs/react';
import { ClipboardList, PackageMinus, PackagePlus, ScrollText, Warehouse } from 'lucide-react';
import type { ReactNode } from 'react';

import { stockLevel, stockLevelBadges, unitName } from '@/components/stock/stockLevel';
import { Badge } from '@/components/ui/Badge';
import { Banner } from '@/components/ui/Banner';
import { ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import { useCanWrite } from '@/hooks/useCanWrite';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDateTime } from '@/lib/dates';
import { formatQuantity } from '@/lib/format';
import type { CatalogEstablishment, Product } from '@/types/catalog';
import type { JournalEntry } from '@/types/stock';
import { movementLabels } from '@/types/stock';

interface Props {
    establishment: CatalogEstablishment;
    products: Product[];
    movements: JournalEntry[];
}

export default function StockIndex({ establishment, products, movements }: Props) {
    const canWrite = useCanWrite();
    const base = `/establishments/${establishment.id}`;
    const flagged = products.filter(
        (product) => product.is_active && ['out', 'low'].includes(stockLevel(product)),
    ).length;

    return (
        <>
            <Head title="Stocks" />
            <PageHeader
                title="Stocks"
                description={`Niveaux de stock et mouvements de ${establishment.name}.`}
                actions={
                    canWrite &&
                    products.length > 0 && (
                        <>
                            <ButtonLink href={`${base}/inventories/create`} variant="secondary" icon={ClipboardList}>
                                Inventaire
                            </ButtonLink>
                            <ButtonLink href={`${base}/losses/create`} variant="secondary" icon={PackageMinus}>
                                Perte ou casse
                            </ButtonLink>
                            <ButtonLink href={`${base}/purchases/create`} icon={PackagePlus}>
                                Entrée de stock
                            </ButtonLink>
                        </>
                    )
                }
            />
            {flagged > 0 && (
                <Banner tone="warning">
                    {flagged === 1
                        ? '1 produit en vente est en rupture ou sous son seuil d’alerte.'
                        : `${flagged} produits en vente sont en rupture ou sous leur seuil d’alerte.`}
                </Banner>
            )}
            {products.length === 0 ? (
                <Card>
                    <EmptyState icon={Warehouse} title="Aucun produit">
                        Ajoutez d'abord des produits au catalogue de cet établissement.
                    </EmptyState>
                </Card>
            ) : (
                <Levels products={products} />
            )}
            <section className="flex flex-col gap-3">
                <h2 className="text-base font-semibold text-ink">Derniers mouvements</h2>
                {movements.length === 0 ? (
                    <Card>
                        <EmptyState icon={ScrollText} title="Aucun mouvement">
                            Les entrées, pertes et inventaires apparaîtront ici.
                        </EmptyState>
                    </Card>
                ) : (
                    <Journal movements={movements} />
                )}
            </section>
        </>
    );
}

function Levels({ products }: { products: Product[] }) {
    return (
        <Table>
            <thead>
                <tr>
                    <Th>Produit</Th>
                    <Th className="text-right">En stock</Th>
                    <Th className="text-right">Seuil d'alerte</Th>
                    <Th>État</Th>
                </tr>
            </thead>
            <tbody>
                {products.map((product) => {
                    const level = stockLevel(product);
                    const unit = unitName(product.stock_unit);
                    return (
                        <Tr key={product.id}>
                            <Td>
                                <span className={cx('font-medium', !product.is_active && 'text-ink-muted')}>
                                    {product.name}
                                </span>
                                <p className="text-xs text-ink-subtle">
                                    {unit}
                                    {product.pack_size > 1 && (
                                        <span className="tabular-nums"> · casier de {product.pack_size}</span>
                                    )}
                                    {!product.is_active && ' · retiré de la vente'}
                                </p>
                            </Td>
                            <Td
                                className={cx(
                                    'text-right font-medium tabular-nums',
                                    level === 'out' && 'text-danger-ink',
                                    level === 'low' && 'text-warning-ink',
                                )}
                            >
                                {formatQuantity(product.stock_quantity)}
                            </Td>
                            <Td className="text-right text-ink-muted tabular-nums">
                                {Number(product.alert_threshold) > 0 ? formatQuantity(product.alert_threshold) : '—'}
                            </Td>
                            <Td>
                                <Badge tone={stockLevelBadges[level].tone}>{stockLevelBadges[level].label}</Badge>
                            </Td>
                        </Tr>
                    );
                })}
            </tbody>
        </Table>
    );
}

function Journal({ movements }: { movements: JournalEntry[] }) {
    return (
        <Table>
            <thead>
                <tr>
                    <Th>Date</Th>
                    <Th>Produit</Th>
                    <Th>Mouvement</Th>
                    <Th className="text-right">Quantité</Th>
                    <Th>Motif</Th>
                    <Th>Par</Th>
                </tr>
            </thead>
            <tbody>
                {movements.map((movement) => {
                    const delta = Number(movement.quantity_delta);
                    return (
                        <Tr key={movement.id}>
                            <Td className="whitespace-nowrap text-ink-muted tabular-nums">
                                {formatDateTime(movement.created_at)}
                            </Td>
                            <Td className="font-medium">{movement.product_name}</Td>
                            <Td className="text-ink-muted">{movementLabels[movement.type]}</Td>
                            <Td
                                className={cx(
                                    'text-right font-medium whitespace-nowrap tabular-nums',
                                    delta < 0 ? 'text-danger-ink' : 'text-success-ink',
                                )}
                            >
                                {delta > 0 ? '+' : '−'}
                                {formatQuantity(Math.abs(delta))} {unitName(movement.stock_unit, delta)}
                            </Td>
                            <Td className="text-ink-muted">{movement.reason ?? '—'}</Td>
                            <Td className="text-ink-muted">{movement.author ?? 'Propriétaire'}</Td>
                        </Tr>
                    );
                })}
            </tbody>
        </Table>
    );
}

StockIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
