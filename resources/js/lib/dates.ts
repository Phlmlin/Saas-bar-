// A fixed zone keeps server and browser renders identical.
const date = new Intl.DateTimeFormat('fr-FR', { dateStyle: 'long', timeZone: 'Africa/Libreville' });

export function formatDate(iso: string): string {
    return date.format(new Date(iso));
}
