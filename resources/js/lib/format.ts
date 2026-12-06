const dateTime = new Intl.DateTimeFormat('fr-FR', { dateStyle: 'short', timeStyle: 'medium' });

export function formatDate(value: string | null) {
    return value ? dateTime.format(new Date(value)) : '—';
}

export function formatMs(value: number | null) {
    return value !== null ? `${value} ms` : '—';
}

const time = new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' });

export function formatTime(value: string) {
    return time.format(new Date(value));
}

export function formatDuration(seconds: number) {
    const minutes = Math.floor(seconds / 60);
    if (minutes === 0) return `${seconds} s`;
    if (minutes < 60) return `${minutes} min`;
    return `${Math.floor(minutes / 60)} h ${String(minutes % 60).padStart(2, '0')} min`;
}

export function formatPercent(value: number | null) {
    return value === null ? 'Aucune donnée' : `${value.toLocaleString('fr-FR', { maximumFractionDigits: 2 })} %`;
}
