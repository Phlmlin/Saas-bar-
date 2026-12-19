import { formatXaf } from '@/lib/format';

export type ShiftStatus = 'open' | 'closed';

/** An open till as the floor screens see it: when and by whom, never what it holds. */
export interface OpenTill {
    id: number;
    opened_by: string | null;
    opened_at: string;
}

export interface Till {
    establishment_id: number;
    open: OpenTill | null;
}

/** One line of the closings a manager reviews. */
export interface Closing {
    id: number;
    status: ShiftStatus;
    opened_by: string | null;
    opening_float_xaf: number;
    declared_total_xaf: number | null;
    expected_total_xaf: number | null;
    discrepancy_xaf: number | null;
    opened_at: string;
    closed_at: string | null;
}

/** A closed till, shown only once its blind count is recorded. */
export interface ShiftRecap {
    id: number;
    opened_by: string | null;
    opening_float_xaf: number;
    declared_cash_xaf: number;
    declared_mobile_money_xaf: number;
    declared_card_xaf: number;
    expected_cash_xaf: number;
    expected_mobile_money_xaf: number;
    expected_card_xaf: number;
    discrepancy_xaf: number;
    closing_note: string | null;
    opened_at: string;
    closed_at: string;
}

/** Any gap, short or over, is a cash discrepancy and shows in red; a balanced till in green. */
export function discrepancyTone(amount: number): 'danger' | 'success' {
    return amount === 0 ? 'success' : 'danger';
}

export function discrepancyLabel(amount: number): string {
    if (amount < 0) {
        return 'Manquant';
    }
    return amount > 0 ? 'Excédent' : 'Caisse juste';
}

/** `+1 500 FCFA` for a surplus, `-2 000 FCFA` for a shortfall. */
export function formatDiscrepancy(amount: number): string {
    return amount > 0 ? `+${formatXaf(amount)}` : formatXaf(amount);
}
