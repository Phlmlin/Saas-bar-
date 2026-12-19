import type { PrepStatus } from '@/types/pos';

export type Station = 'bar' | 'kitchen';

export interface PrepLine {
    id: number;
    name: string;
    quantity: number;
    prep_status: PrepStatus;
}

/** A bill as the bar or the kitchen sees it: what to prepare and since when, never its price. */
export interface PrepTicket {
    order_id: number;
    order_number: string;
    table: string | null;
    status: Extract<PrepStatus, 'pending' | 'preparing' | 'ready'>;
    since: string;
    lines: PrepLine[];
}

export const stationLabels: Record<Station, string> = {
    bar: 'Bar',
    kitchen: 'Cuisine',
};
