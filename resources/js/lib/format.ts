const xaf = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 0 });

/**
 * Formats an amount in FCFA, e.g. `12 500 FCFA`. Amounts are whole francs (BIGINT, no
 * cents); render the result inside a `tabular-nums` element so columns line up.
 */
export function formatXaf(amount: number): string {
    return `${xaf.format(Math.round(amount))}\u00a0FCFA`;
}
