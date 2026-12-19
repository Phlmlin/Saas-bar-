import type { PaymentMethod } from '@/types/pos';

/** A regular customer's tab: what they owe and how far they may go. */
export interface CustomerTab {
    id: number;
    establishment_id: number;
    customer_name: string;
    phone: string | null;
    credit_limit_xaf: number;
    current_balance_xaf: number;
    is_active: boolean;
    created_at: string;
}

export type TabTransactionType = 'charge' | 'repayment';

/** One line of a tab's history. */
export interface TabHistoryLine {
    id: number;
    type: TabTransactionType;
    amount_xaf: number;
    payment_method: PaymentMethod | null;
    order_number: string | null;
    recorded_by: string | null;
    created_at: string;
}

/** What is left before the limit; negative once it is passed. */
export function headroomOf(tab: CustomerTab): number {
    return tab.credit_limit_xaf - tab.current_balance_xaf;
}
