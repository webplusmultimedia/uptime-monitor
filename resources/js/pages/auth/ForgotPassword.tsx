import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import GuestLayout from '../../layouts/GuestLayout';

export default function ForgotPassword() {
    return (
        <GuestLayout title="Mot de passe oublié">
            <p className="text-sm text-zinc-600">
                Indiquez votre email : nous vous enverrons un lien pour choisir un nouveau mot de passe.
            </p>
            <Form action="/forgot-password" method="post" className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Button type="submit" disabled={processing}>
                            Envoyer le lien
                        </Button>
                    </>
                )}
            </Form>
            <Link href="/login" className="text-sm text-zinc-600 underline">
                Retour à la connexion
            </Link>
        </GuestLayout>
    );
}
