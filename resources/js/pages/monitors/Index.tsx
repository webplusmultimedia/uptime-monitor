import AppLayout from '../../layouts/AppLayout';

export default function Index() {
    return (
        <AppLayout title="Moniteurs">
            <p className="rounded-xl border border-dashed border-zinc-300 bg-white p-8 text-center text-zinc-500">
                Aucun moniteur pour l'instant.
            </p>
        </AppLayout>
    );
}
