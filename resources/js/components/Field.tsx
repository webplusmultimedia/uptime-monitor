import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export default function Field({ label, name, error, ...input }: Props) {
    return (
        <label className="flex flex-col gap-1 text-sm">
            <span className="font-medium text-zinc-700">{label}</span>
            <input
                name={name}
                className="rounded-md border border-zinc-300 px-3 py-2 text-zinc-900 outline-none focus:border-zinc-500 focus:ring-2 focus:ring-zinc-200"
                aria-invalid={error ? true : undefined}
                {...input}
            />
            {error && <span className="text-red-600">{error}</span>}
        </label>
    );
}
