import type { Tone } from '@/components/ui/Badge';

export type TableStatus = 'free' | 'occupied' | 'bill_requested';

export interface DiningTable {
    id: number;
    establishment_id: number;
    name: string;
    zone: string;
    capacity: number | null;
    status: TableStatus;
}

export const tableStatuses: Record<TableStatus, { label: string; tone: Tone }> = {
    free: { label: 'Libre', tone: 'success' },
    occupied: { label: 'Occupée', tone: 'primary' },
    bill_requested: { label: 'Addition demandée', tone: 'warning' },
};

const collator = new Intl.Collator('fr', { numeric: true, sensitivity: 'base' });

/** Groups tables by zone, each sorted naturally: « Table 2 » comes before « Table 10 ». */
export function byZone(tables: DiningTable[]): { zone: string; tables: DiningTable[] }[] {
    const zones = new Map<string, DiningTable[]>();
    for (const table of tables) {
        zones.set(table.zone, [...(zones.get(table.zone) ?? []), table]);
    }

    return [...zones.entries()]
        .sort(([a], [b]) => collator.compare(a, b))
        .map(([zone, list]) => ({ zone, tables: list.sort((a, b) => collator.compare(a.name, b.name)) }));
}
