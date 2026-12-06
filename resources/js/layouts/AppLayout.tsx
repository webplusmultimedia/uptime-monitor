import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Status from '../components/Status';
import type { SharedProps } from '../types';

interface Props {
    title: string;
    children: ReactNode;
}

export default function AppLayout({ title, children }: Props) {
    const { name, auth } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-zinc-50 text-zinc-900">
            <Head title={title} />
            <header className="border-b border-zinc-200 bg-white">
                <nav className="mx-auto flex max-w-5xl items-center gap-6 px-6 py-3 text-sm">
                    <span className="font-semibold">{name}</span>
                    <Link href="/monitors" className="text-zinc-600 hover:text-zinc-900">
                        Moniteurs
                    </Link>
                    <span className="ml-auto text-zinc-500">{auth.user?.name}</span>
                    <Link href="/logout" method="post" as="button" className="text-zinc-600 hover:text-zinc-900">
                        Déconnexion
                    </Link>
                </nav>
            </header>
            <main className="mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8">
                <h1 className="text-2xl font-semibold">{title}</h1>
                <Status />
                {children}
            </main>
        </div>
    );
}
