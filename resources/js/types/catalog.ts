export type Destination = 'bar' | 'kitchen' | 'none';

export interface Category {
    id: number;
    establishment_id: number;
    name: string;
    sort_order: number;
}

export interface Product {
    id: number;
    establishment_id: number;
    category_id: number;
    name: string;
    sku: string | null;
    sale_price_xaf: number;
    cost_price_xaf: number;
    destination: Destination;
    stock_unit: string;
    pack_size: number;
    /** Glasses served from one bottle for a product sold by the glass, else 1. */
    doses_per_unit: number;
    /** NUMERIC(10, 2) values, sent as text to keep them exact. */
    stock_quantity: string;
    alert_threshold: string;
    is_active: boolean;
}

export interface CatalogEstablishment {
    id: number;
    name: string;
    city: string | null;
}

export const destinationLabels: Record<Destination, string> = {
    bar: 'Bar',
    kitchen: 'Cuisine',
    none: 'Aucune préparation',
};

export const stockUnitLabels: Record<string, string> = {
    bouteille: 'Bouteille',
    verre: 'Verre',
    plat: 'Plat',
};
