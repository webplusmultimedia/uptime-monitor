import { Link } from '@inertiajs/react';

import AvailabilityBars from '../../components/AvailabilityBars';
import ResponseTimeChart from '../../components/ResponseTimeChart';
import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { formatDate, formatDuration, formatMs, formatPercent } from '../../lib/format';
import type { Availability, CheckPoint, IncidentRow, Monitor, Uptime } from '../../types';

interface Props {
    monitor: Monitor;
    uptime: Uptime;
    availability: Availability;
    checks: CheckPoint[];
    incidents: IncidentRow[];
}

const windows: { key: keyof Uptime; label: string }[] = [
    { key: 'week', label: 'Disponibilité 7 jours' },
    { key: 'month', label: 'Disponibilité 30 jours' },
];

export default function Show({ monitor, uptime, availability, checks, incidents }: Props) {
    const base = `/monitors/${monitor.id}`;

    return (
        <AppLayout title={monitor.name}>
            <section className="flex flex-wrap items-center gap-3">
                <StatusBadge status={monitor.status} />
                <a href={monitor.url} target="_blank" rel="noreferrer" className="text-sm text-zinc-600 underline">
                    {monitor.url}
                </a>
                <div className="ml-auto flex items-center gap-3 text-sm">
                    <Link href={`${base}/edit`} className="text-zinc-600 hover:text-zinc-900">
                        Modifier
                    </Link>
                    <Link
                        href={`${base}/pause`}
                        method={monitor.is_active ? 'post' : 'delete'}
                        as="button"
                        className="text-zinc-600 hover:text-zinc-900"
                    >
                        {monitor.is_active ? 'Mettre en pause' : 'Reprendre'}
                    </Link>
                    <Link
                        href={base}
                        method="delete"
                        as="button"
                        className="text-red-600 hover:text-red-800"
                        onBefore={() => window.confirm(`Supprimer le moniteur « ${monitor.name} » ?`)}
                    >
                        Supprimer
                    </Link>
                </div>
            </section>

            <section className="rounded-xl bg-white p-5 shadow-sm">
                <div className="mb-4 flex items-baseline justify-between gap-3">
                    <h2 className="font-medium">Disponibilité (24 h)</h2>
                    <span className="text-sm font-semibold tabular-nums">{formatPercent(uptime.day)}</span>
                </div>
                <AvailabilityBars availability={availability} />
            </section>

            <section className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                {windows.map(({ key, label }) => (
                    <div key={key} className="rounded-xl bg-white p-5 shadow-sm">
                        <div className="text-sm text-zinc-500">{label}</div>
                        <div className="mt-1 text-2xl font-semibold tabular-nums">{formatPercent(uptime[key])}</div>
                    </div>
                ))}
            </section>

            <section className="rounded-xl bg-white p-5 shadow-sm">
                <h2 className="mb-4 font-medium">Temps de réponse (24 h)</h2>
                <ResponseTimeChart checks={checks} />
            </section>

            <dl className="grid grid-cols-2 gap-4 rounded-xl bg-white p-5 text-sm shadow-sm sm:grid-cols-4">
                <div>
                    <dt className="text-zinc-500">Intervalle</dt>
                    <dd className="font-medium">{monitor.interval_minutes} min</dd>
                </div>
                <div>
                    <dt className="text-zinc-500">Code attendu</dt>
                    <dd className="font-medium">{monitor.expected_status ?? '2xx ou 3xx'}</dd>
                </div>
                <div>
                    <dt className="text-zinc-500">Dernier temps de réponse</dt>
                    <dd className="font-medium">{formatMs(monitor.last_response_time_ms)}</dd>
                </div>
                <div>
                    <dt className="text-zinc-500">Dernière vérification</dt>
                    <dd className="font-medium">{formatDate(monitor.last_checked_at)}</dd>
                </div>
            </dl>

            <section className="rounded-xl bg-white shadow-sm">
                <h2 className="border-b border-zinc-200 px-5 py-4 font-medium">Incidents</h2>
                {incidents.length === 0 ? (
                    <p className="px-5 py-6 text-sm text-zinc-500">Aucun incident.</p>
                ) : (
                    <ul className="divide-y divide-zinc-200 text-sm">
                        {incidents.map((incident) => (
                            <li key={incident.id} className="flex flex-wrap items-baseline gap-x-6 gap-y-1 px-5 py-3">
                                <span className="font-medium">
                                    {incident.resolved_at === null
                                        ? 'En cours'
                                        : formatDuration(incident.duration_seconds ?? 0)}
                                </span>
                                <span className="text-zinc-500">
                                    {formatDate(incident.started_at)}
                                    {incident.resolved_at !== null && ` → ${formatDate(incident.resolved_at)}`}
                                </span>
                                <span className="w-full truncate text-zinc-600">{incident.cause}</span>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </AppLayout>
    );
}
