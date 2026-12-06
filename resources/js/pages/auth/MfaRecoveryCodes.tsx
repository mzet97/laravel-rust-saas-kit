import { Link } from '@inertiajs/react';
import { useState } from 'react';

type Props = {
    recoveryCodes: string[];
};

export default function MfaRecoveryCodes({ recoveryCodes }: Props) {
    const [copied, setCopied] = useState(false);

    const copyCodes = async () => {
        try {
            await navigator.clipboard.writeText(recoveryCodes.join('\n'));
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        } catch {
            setCopied(false);
        }
    };

    return (
        <div className="flex min-h-screen items-center justify-center px-6 py-10">
            <div className="w-full max-w-lg space-y-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Save your recovery codes</h1>
                    <p className="mt-2 text-sm text-zinc-500">
                        Each code works once. Save them somewhere private; they will not be shown again.
                    </p>
                </div>
                <div className="space-y-3 rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                    <div className="flex justify-end">
                        <button
                            type="button"
                            onClick={copyCodes}
                            className="rounded-md border border-zinc-300 px-2.5 py-1 text-xs font-medium hover:bg-zinc-100 dark:border-zinc-700 dark:hover:bg-zinc-900"
                        >
                            {copied ? 'Copied all codes!' : 'Copy all codes'}
                        </button>
                    </div>
                    <ul className="grid grid-cols-2 gap-3 font-mono text-sm">
                        {recoveryCodes.map((code) => (
                            <li key={code}>{code}</li>
                        ))}
                    </ul>
                </div>
                <Link
                    href="/dashboard"
                    className="block rounded-lg bg-zinc-900 px-4 py-2 text-center text-sm font-medium text-white dark:bg-white dark:text-zinc-900"
                >
                    Continue to dashboard
                </Link>
            </div>
        </div>
    );
}
