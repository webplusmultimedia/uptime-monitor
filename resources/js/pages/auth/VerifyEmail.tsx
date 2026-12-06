import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import GuestLayout from '../../layouts/GuestLayout';

interface Props {
    email: string;
}

export default function VerifyEmail({ email }: Props) {
    return (
        <GuestLayout title="Vérifiez votre email">
            <p className="text-sm text-zinc-600">
                Un lien de vérification a été envoyé à <strong className="text-zinc-900">{email}</strong>. Cliquez
                dessus pour activer votre compte.
            </p>
            <Form action="/verify-email" method="post">
                {({ processing }) => (
                    <Button type="submit" disabled={processing} className="w-full">
                        Renvoyer le lien
                    </Button>
                )}
            </Form>
            <Link href="/logout" method="post" as="button" className="text-sm text-zinc-600 underline">
                Se déconnecter
            </Link>
        </GuestLayout>
    );
}
