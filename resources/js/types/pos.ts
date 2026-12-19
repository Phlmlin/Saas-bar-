import type { Tone } from '@/components/ui/Badge';

export type OrderStatus = 'open' | 'sent' | 'ready' | 'served' | 'paid' | 'cancelled';
export type PrepStatus = 'pending' | 'preparing' | 'ready' | 'served' | 'cancelled';
export type PaymentMethod = 'cash' | 'airtel_money' | 'moov_money' | 'card' | 'tab';

/** A product as the till shows it: its price and whether it runs low, nothing else. */
export interface MenuItem {
    id: number;
    category_id: number;
    name: string;
    sale_price_xaf: number;
    stock_unit: string;
    low_stock: boolean;
}

export interface RunningOrder {
    id: number;
    order_number: string;
    table_id: number | null;
    status: OrderStatus;
    total_xaf: number;
    created_at: string;
}

export interface TicketLine {
    id: number;
    product_id: number;
    name: string;
    quantity: number;
    unit_price_xaf: number;
    total_xaf: number;
    prep_status: PrepStatus;
}

export interface Ticket {
    id: number;
    order_number: string;
    table_id: number | null;
    status: OrderStatus;
    subtotal_xaf: number;
    discount_xaf: number;
    total_xaf: number;
    lines: TicketLine[];
}

export const paymentMethods: { value: PaymentMethod; label: string }[] = [
    { value: 'cash', label: 'Espèces' },
    { value: 'airtel_money', label: 'Airtel Money' },
    { value: 'moov_money', label: 'Moov Money' },
    { value: 'card', label: 'Carte' },
];

export const prepStatuses: Record<PrepStatus, { label: string; tone: Tone }> = {
    pending: { label: 'En attente', tone: 'neutral' },
    preparing: { label: 'En préparation', tone: 'warning' },
    ready: { label: 'Prêt', tone: 'success' },
    served: { label: 'Servi', tone: 'primary' },
    cancelled: { label: 'Annulé', tone: 'danger' },
};

export const orderStatuses: Record<OrderStatus, { label: string; tone: Tone }> = {
    open: { label: 'Ouverte', tone: 'neutral' },
    sent: { label: 'Envoyée', tone: 'primary' },
    ready: { label: 'Prête', tone: 'success' },
    served: { label: 'Servie', tone: 'success' },
    paid: { label: 'Encaissée', tone: 'neutral' },
    cancelled: { label: 'Annulée', tone: 'danger' },
};

/** Someone who may approve a correction with their PIN at this till. */
export interface Approver {
    id: number;
    name: string;
    role: 'owner' | 'manager';
}
