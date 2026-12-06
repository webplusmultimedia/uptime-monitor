import { Link } from '@inertiajs/react';

import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { formatMs } from '../../lib/format';
import type { Monitor } from '../../types';

export default function Index({ monitors }: { monitors: Monitor[] }) {
    return (
        <AppLayout title="Moniteurs">
            <div>
                <Link
                    href="/monitors/create"
                    className="inline-block rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700"
                >
                    Créer un moniteur
                </Link>
            </div>
            {monitors.length === 0 ? (
                <p className="rounded-xl border border-dashed border-zinc-300 bg-white p-8 text-center text-zinc-500">
                    Aucun moniteur pour l'instant. Créez-en un pour commencer la surveillance.
                </p>
            ) : (
                <ul className="divide-y divide-zinc-200 rounded-xl bg-white shadow-sm">
                    {monitors.map((monitor) => (
                        <li key={monitor.id}>
                            <Link
                                href={`/monitors/${monitor.id}`}
                                className="flex items-center gap-4 px-5 py-4 hover:bg-zinc-50"
                            >
                                <StatusBadge status={monitor.status} />
                                <span className="flex min-w-0 flex-col">
                                    <span className="font-medium">{monitor.name}</span>
                                    <span className="truncate text-sm text-zinc-500">{monitor.url}</span>
                                </span>
                                <span className="ml-auto text-sm whitespace-nowrap text-zinc-500">
                                    {formatMs(monitor.last_response_time_ms)}
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
