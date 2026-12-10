import { useState } from 'react';

import { formatDuration, formatTime } from '../lib/format';
import type { Availability, AvailabilityBar } from '../types';

const colors = (bar: AvailabilityBar) => {
    if (bar.checks === 0) return 'bg-zinc-200';
    const share = bar.up / bar.checks;
    if (share >= 0.99) return 'bg-emerald-500';
    if (share >= 0.95) return 'bg-lime-500';
    if (share >= 0.85) return 'bg-amber-400';
    if (share >= 0.5) return 'bg-orange-500';
    return 'bg-red-500';
};

const label = (bar: AvailabilityBar) => {
    const start = new Date(bar.start);
    const end = new Date(start.getTime() + 3_600_000);
    const range = `${formatTime(bar.start)} – ${formatTime(end.toISOString())}`;

    if (bar.checks === 0) return `${range} · aucune vérification`;
    return `${range} · ${bar.up}/${bar.checks} checks OK (${Math.round((bar.up / bar.checks) * 100)} %)`;
};

export default function AvailabilityBars({ availability }: { availability: Availability }) {
    const [selected, setSelected] = useState<string | null>(null);
    const incident = availability.incidents > 1 ? 'incidents' : 'incident';
    const selectedBar = availability.bars.find((bar) => bar.start === selected);

    return (
        <div>
            <div className="flex h-10 gap-1" role="group" aria-label="Disponibilité des dernières 24 heures">
                {availability.bars.map((bar) => (
                    <button
                        key={bar.start}
                        type="button"
                        aria-label={label(bar)}
                        aria-pressed={bar.start === selected}
                        title={label(bar)}
                        onClick={() => setSelected(bar.start === selected ? null : bar.start)}
                        className={`min-w-0 flex-1 cursor-pointer rounded-full ${colors(bar)}`}
                    />
                ))}
            </div>
            {selectedBar && <p className="mt-3 text-sm text-zinc-600">{label(selectedBar)}</p>}
            <p className="mt-3 text-sm text-zinc-500">
                {availability.incidents} {incident}, {formatDuration(availability.down_seconds)} d'indisponibilité
            </p>
        </div>
    );
}
