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

const day = new Intl.DateTimeFormat('fr-FR', { weekday: 'short', day: 'numeric', month: 'short', timeZone: 'UTC' });

/** A calendar day sent as `YYYY-MM-DD`, already in Gabon's time, e.g. `ven. 19 déc.`. */
export function formatDay(isoDate: string): string {
    return day.format(new Date(`${isoDate}T00:00:00Z`));
}
