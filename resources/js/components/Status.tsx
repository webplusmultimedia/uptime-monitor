import { usePage } from '@inertiajs/react';

import type { SharedProps } from '../types';

export default function Status() {
    const { status } = usePage<SharedProps>().props;

    if (typeof status !== 'string') return null;

    return <p className="rounded-md bg-emerald-50 px-3 py-2 text-sm text-emerald-800">{status}</p>;
}
