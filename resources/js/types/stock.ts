export type StockMovementType = 'purchase' | 'sale' | 'loss' | 'inventory_adjustment' | 'cancellation_restock';

export interface JournalEntry {
    id: number;
    type: StockMovementType;
    product_name: string;
    stock_unit: string;
    /** NUMERIC(10, 2), sent as text to keep it exact; negative for an outgoing movement. */
    quantity_delta: string;
    reason: string | null;
    /** `null` when the author's account is out of the viewer's sight (the owner, for a manager). */
    author: string | null;
    created_at: string;
}

/** A product on the inventory sheet: the theoretical stock is left out on purpose. */
export interface CountSheetLine {
    id: number;
    category_id: number;
    name: string;
    stock_unit: string;
    pack_size: number;
}

export const movementLabels: Record<StockMovementType, string> = {
    purchase: 'Entrée',
    sale: 'Vente',
    loss: 'Perte ou casse',
    inventory_adjustment: 'Inventaire',
    cancellation_restock: 'Retour en stock',
};
