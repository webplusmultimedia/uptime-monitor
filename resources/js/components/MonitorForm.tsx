import { Form, Link } from '@inertiajs/react';

import type { Monitor } from '../types';
import Button from './Button';
import Field from './Field';

interface Props {
    action: string;
    method: 'post' | 'put';
    monitor?: Monitor;
    submitLabel: string;
    cancelHref: string;
}

export default function MonitorForm({ action, method, monitor, submitLabel, cancelHref }: Props) {
    return (
        <Form
            action={action}
            method={method}
            className="flex max-w-xl flex-col gap-4 rounded-xl bg-white p-6 shadow-sm"
        >
            {({ errors, processing }) => (
                <>
                    <Field label="Nom" name="name" defaultValue={monitor?.name} required error={errors.name} />
                    <Field
                        label="URL"
                        name="url"
                        type="url"
                        placeholder="https://exemple.com"
                        defaultValue={monitor?.url}
                        required
                        error={errors.url}
                    />
                    <label className="flex flex-col gap-1 text-sm">
                        <span className="font-medium text-zinc-700">Vérifier toutes les</span>
                        <select
                            name="interval_minutes"
                            defaultValue={monitor?.interval_minutes ?? 5}
                            className="rounded-md border border-zinc-300 px-3 py-2 text-zinc-900"
                        >
                            <option value={1}>1 minute</option>
                            <option value={5}>5 minutes</option>
                            <option value={15}>15 minutes</option>
                        </select>
                        {errors.interval_minutes && <span className="text-red-600">{errors.interval_minutes}</span>}
                    </label>
                    <Field
                        label="Code HTTP attendu (facultatif)"
                        name="expected_status"
                        type="number"
                        min={100}
                        max={599}
                        placeholder="Tout code 2xx ou 3xx"
                        defaultValue={monitor?.expected_status ?? ''}
                        error={errors.expected_status}
                    />
                    <div className="flex items-center gap-4">
                        <Button type="submit" disabled={processing}>
                            {submitLabel}
                        </Button>
                        <Link href={cancelHref} className="text-sm text-zinc-600 hover:text-zinc-900">
                            Annuler
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}
