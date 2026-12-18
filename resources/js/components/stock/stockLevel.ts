import type { Tone } from '@/components/ui/Badge';
import { stockUnitLabels } from '@/types/catalog';
import type { Product } from '@/types/catalog';

export type StockLevel = 'out' | 'low' | 'empty' | 'ok';

/**
 * Only products with an alert threshold are watched: they show as out of stock or low and count
 * in the warning. Without a threshold (a dish cooked to order, say), an empty stock is just shown.
 */
export function stockLevel(product: Pick<Product, 'stock_quantity' | 'alert_threshold'>): StockLevel {
    const quantity = Number(product.stock_quantity);
    const threshold = Number(product.alert_threshold);
    if (threshold > 0) {
        if (quantity <= 0) {
            return 'out';
        }
        return quantity <= threshold ? 'low' : 'ok';
    }
    return quantity <= 0 ? 'empty' : 'ok';
}

export const stockLevelBadges: Record<StockLevel, { tone: Tone; label: string }> = {
    out: { tone: 'danger', label: 'Rupture' },
    low: { tone: 'warning', label: 'Sous le seuil' },
    empty: { tone: 'neutral', label: 'Vide' },
    ok: { tone: 'success', label: 'Disponible' },
};

/** The stock unit in lower case, plural above one: `1 bouteille`, `2,5 bouteilles`. */
export function unitName(unit: string, quantity?: string | number): string {
    const name = (stockUnitLabels[unit] ?? unit).toLowerCase();
    return quantity !== undefined && Math.abs(Number(quantity)) >= 2 ? `${name}s` : name;
}
