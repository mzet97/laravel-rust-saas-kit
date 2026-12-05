import { Link } from '@inertiajs/react';

type Props = {
    recoveryCodes: string[];
};

export default function MfaRecoveryCodes({ recoveryCodes }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center px-6 py-10">
            <div className="w-full max-w-lg space-y-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Save your recovery codes</h1>
                    <p className="mt-2 text-sm text-zinc-500">
                        Each code works once. Save them somewhere private; they will not be shown again.
                    </p>
                </div>
                <ul className="grid grid-cols-2 gap-3 rounded-xl border border-zinc-200 p-4 font-mono text-sm dark:border-zinc-800">
                    {recoveryCodes.map((code) => (
                        <li key={code}>{code}</li>
                    ))}
                </ul>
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
