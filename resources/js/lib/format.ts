const xaf = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });
const quantity = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 2 });

/**
 * Formats an amount in FCFA, e.g. `12 500 FCFA`. Amounts are whole francs (BIGINT, no
 * cents); render the result inside a `tabular-nums` element so columns line up.
 */
export function formatXaf(amount: number): string {
    return `${xaf.format(Math.round(amount))}\u00a0FCFA`;
}

/**
 * Formats a stock quantity (NUMERIC(10, 2) sent as text), e.g. `1 250` or `2,5`. Render it inside
 * a `tabular-nums` element.
 */
export function formatQuantity(value: string | number): string {
    return quantity.format(Number(value));
}
