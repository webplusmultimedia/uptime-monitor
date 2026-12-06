import { Form, Link } from '@inertiajs/react';

import Button from '../../components/Button';
import Field from '../../components/Field';
import GuestLayout from '../../layouts/GuestLayout';

interface Props {
    can_register: boolean;
}

export default function Login({ can_register }: Props) {
    return (
        <GuestLayout title="Connexion">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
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
                        <Field
                            label="Mot de passe"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm text-zinc-700">
                            <input type="checkbox" name="remember" value="1" />
                            Se souvenir de moi
                        </label>
                        <Button type="submit" disabled={processing}>
                            Se connecter
                        </Button>
                    </>
                )}
            </Form>
            <div className="flex justify-between text-sm text-zinc-600">
                <Link href="/forgot-password" className="underline">
                    Mot de passe oublié ?
                </Link>
                {can_register && (
                    <Link href="/register" className="font-medium text-zinc-900 underline">
                        Créer un compte
                    </Link>
                )}
            </div>
        </GuestLayout>
    );
}
