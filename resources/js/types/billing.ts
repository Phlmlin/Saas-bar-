export type BillingCycle = 'monthly' | 'yearly';
export type SubscriptionPaymentMethod = 'airtel_money' | 'moov_money' | 'cash' | 'bank_transfer';

export interface Plan {
    id: number;
    name: string;
    price_monthly_xaf: number;
    price_yearly_xaf: number;
    max_establishments: number;
}

export const billingCycleLabels: Record<BillingCycle, string> = {
    monthly: 'Mensuel',
    yearly: 'Annuel',
};

export const paymentMethodLabels: Record<SubscriptionPaymentMethod, string> = {
    airtel_money: 'Airtel Money',
    moov_money: 'Moov Money',
    cash: 'Espèces',
    bank_transfer: 'Virement bancaire',
};

/** Every method but cash leaves a transaction number, which the server requires. */
export function needsReference(method: SubscriptionPaymentMethod): boolean {
    return method !== 'cash';
}
