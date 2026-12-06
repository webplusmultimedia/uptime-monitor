import type { MonitorStatus } from '../types';

const styles: Record<MonitorStatus, { label: string; className: string }> = {
    up: { label: 'En ligne', className: 'bg-emerald-100 text-emerald-800' },
    down: { label: 'Hors ligne', className: 'bg-red-100 text-red-800' },
    paused: { label: 'En pause', className: 'bg-zinc-200 text-zinc-700' },
    pending: { label: 'Jamais vérifié', className: 'bg-amber-100 text-amber-800' },
};

export default function StatusBadge({ status }: { status: MonitorStatus }) {
    const { label, className } = styles[status];

    return <span className={`rounded-full px-2.5 py-0.5 text-xs font-medium ${className}`}>{label}</span>;
}
