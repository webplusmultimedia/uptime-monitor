import { Link } from '@inertiajs/react';

import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { formatDate, formatMs } from '../../lib/format';
import type { Monitor } from '../../types';

export default function Show({ monitor }: { monitor: Monitor }) {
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
            <dl className="grid grid-cols-2 gap-4 rounded-xl bg-white p-6 text-sm shadow-sm sm:grid-cols-4">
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
        </AppLayout>
    );
}
