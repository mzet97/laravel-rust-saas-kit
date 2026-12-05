import { Form } from '@inertiajs/react';

type Props = {
    secret: string;
    provisioningUri: string;
};

export default function MfaSetup({ secret, provisioningUri }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-lg space-y-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Set up two-factor authentication</h1>
                    <p className="mt-2 text-sm text-zinc-500">
                        Add the account from the provisioning link in an authenticator app, or enter the setup key
                        manually. Two-factor authentication is required for all interactive accounts.
                    </p>
                </div>
                <div className="space-y-2 rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                    <p className="text-xs font-medium uppercase tracking-wide text-zinc-500">Setup key</p>
                    <code className="block break-all text-sm">{secret}</code>
                    <a className="break-all text-xs underline" href={provisioningUri}>
                        Open authenticator provisioning link
                    </a>
                </div>
                <Form method="post" action="/mfa/setup" className="space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="code" className="text-sm font-medium">
                                    Six-digit authenticator code
                                </label>
                                <input
                                    id="code"
                                    name="code"
                                    type="text"
                                    inputMode="numeric"
                                    pattern="[0-9]{6}"
                                    autoComplete="one-time-code"
                                    required
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.code && <p className="mt-1 text-xs text-red-600">{errors.code}</p>}
                            </div>
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                Verify and enable MFA
                            </button>
                        </>
                    )}
                </Form>
                <Form method="post" action="/logout">
                    <button className="text-sm text-zinc-500 underline">Sign out</button>
                </Form>
            </div>
        </div>
    );
}
