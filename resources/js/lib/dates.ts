// A fixed zone keeps server and browser renders identical.
const date = new Intl.DateTimeFormat('fr-FR', { dateStyle: 'long', timeZone: 'Africa/Libreville' });
const dateTime = new Intl.DateTimeFormat('fr-FR', {
    dateStyle: 'short',
    timeStyle: 'short',
    timeZone: 'Africa/Libreville',
});

export function formatDate(iso: string): string {
    return date.format(new Date(iso));
}

export function formatDateTime(iso: string): string {
    return dateTime.format(new Date(iso));
}
