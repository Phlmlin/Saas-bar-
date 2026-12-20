import type { Tone } from '@/components/ui/Badge';

export interface JournalEntry {
    id: number;
    establishment: string | null;
    user: string | null;
    approved_by: string | null;
    action: string;
    amount_xaf: number | null;
    reason: string | null;
    created_at: string;
}

export const auditActions: Record<string, { label: string; tone: Tone }> = {
    'order_item.cancelled': { label: 'Article annulé', tone: 'warning' },
    'order.discounted': { label: 'Remise', tone: 'primary' },
    'order.cancelled': { label: 'Ticket supprimé', tone: 'danger' },
    'shift.discrepancy': { label: 'Manquant / surplus', tone: 'danger' },
    'pin.refused': { label: 'Code secret refusé', tone: 'danger' },
    'cancellations.repeated': { label: 'Annulations répétées', tone: 'warning' },
    'stock.critical': { label: 'Stock faible — à recommander', tone: 'warning' },
    'tab.limit_override': { label: 'Plafond crédit dépassé', tone: 'warning' },
    'customer_tab.opened': { label: 'Crédit client ouvert', tone: 'primary' },
    'customer_tab.limit_changed': { label: 'Plafond crédit modifié', tone: 'primary' },
};
