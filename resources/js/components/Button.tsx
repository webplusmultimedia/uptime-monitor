import type { ButtonHTMLAttributes } from 'react';

export default function Button({ className = '', ...button }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button
            className={`rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-700 disabled:opacity-50 ${className}`}
            {...button}
        />
    );
}
