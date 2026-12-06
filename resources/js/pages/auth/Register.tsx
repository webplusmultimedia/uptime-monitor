import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import GuestLayout from '../../layouts/GuestLayout';

export default function Register() {
    return (
        <GuestLayout title="Créer un compte">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Nom" name="name" autoComplete="name" required error={errors.name} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Mot de passe"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirmation du mot de passe"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing}>
                            Créer mon compte
                        </Button>
                    </>
                )}
            </Form>
            <p className="text-sm text-zinc-600">
                Déjà inscrit ?{' '}
                <Link href="/login" className="font-medium text-zinc-900 underline">
                    Se connecter
                </Link>
            </p>
        </GuestLayout>
    );
}
