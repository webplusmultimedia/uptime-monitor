const dateTime = new Intl.DateTimeFormat('fr-FR', { dateStyle: 'short', timeStyle: 'medium' });

export function formatDate(value: string | null) {
    return value ? dateTime.format(new Date(value)) : '—';
}

export function formatMs(value: number | null) {
    return value !== null ? `${value} ms` : '—';
}
