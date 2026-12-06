import MonitorForm from '../../components/MonitorForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout title="Nouveau moniteur">
            <MonitorForm action="/monitors" method="post" submitLabel="Créer le moniteur" cancelHref="/monitors" />
        </AppLayout>
    );
}
