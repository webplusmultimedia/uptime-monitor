import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Status from '../components/Status';

interface Props {
    title: string;
    children: ReactNode;
}

export default function GuestLayout({ title, children }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-zinc-50 px-6 text-zinc-900">
            <Head title={title} />
            <main className="flex w-full max-w-sm flex-col gap-6 rounded-xl border border-zinc-200 bg-white p-8 shadow-sm">
                <h1 className="text-xl font-semibold">{title}</h1>
                <Status />
                {children}
            </main>
        </div>
    );
}
