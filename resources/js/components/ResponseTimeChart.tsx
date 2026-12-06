import { CartesianGrid, ComposedChart, Line, ResponsiveContainer, Scatter, Tooltip, XAxis, YAxis } from 'recharts';

import { formatTime } from '../lib/format';
import type { CheckPoint } from '../types';

interface Point {
    at: number;
    ms: number | null;
    down: number | null;
    label: string;
}

function toPoints(checks: CheckPoint[]): Point[] {
    return checks.map((check) => ({
        at: new Date(check.checked_at).getTime(),
        ms: check.is_up ? check.response_time_ms : null,
        down: check.is_up ? null : 0,
        label: check.is_up ? `${check.response_time_ms ?? '—'} ms` : 'Hors ligne',
    }));
}

export default function ResponseTimeChart({ checks }: { checks: CheckPoint[] }) {
    if (checks.length === 0) {
        return <p className="py-12 text-center text-sm text-zinc-500">Aucune vérification sur les dernières 24 h.</p>;
    }

    return (
        <ResponsiveContainer width="100%" height={240}>
            <ComposedChart data={toPoints(checks)} margin={{ top: 8, right: 8, bottom: 0, left: 0 }}>
                <CartesianGrid stroke="#e4e4e7" vertical={false} />
                <XAxis
                    dataKey="at"
                    type="number"
                    scale="time"
                    domain={['dataMin', 'dataMax']}
                    tickFormatter={(at: number) => formatTime(new Date(at).toISOString())}
                    tick={{ fontSize: 12, fill: '#71717a' }}
                    stroke="#d4d4d8"
                />
                <YAxis
                    width={56}
                    tickFormatter={(ms: number) => `${ms} ms`}
                    tick={{ fontSize: 12, fill: '#71717a' }}
                    stroke="#d4d4d8"
                />
                <Tooltip
                    content={({ active, payload }) => {
                        const point = payload?.[0]?.payload as Point | undefined;
                        if (!active || !point) return null;
                        return (
                            <div className="rounded-md border border-zinc-200 bg-white px-3 py-2 text-xs shadow-sm">
                                <div className="text-zinc-500">{formatTime(new Date(point.at).toISOString())}</div>
                                <div className="font-medium text-zinc-900">{point.label}</div>
                            </div>
                        );
                    }}
                />
                <Line
                    dataKey="ms"
                    stroke="#2563eb"
                    strokeWidth={2}
                    dot={false}
                    activeDot={{ r: 4 }}
                    connectNulls={false}
                    isAnimationActive={false}
                />
                <Scatter dataKey="down" fill="#dc2626" isAnimationActive={false} />
            </ComposedChart>
        </ResponsiveContainer>
    );
}
