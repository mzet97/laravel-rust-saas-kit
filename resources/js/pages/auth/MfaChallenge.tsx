import { Form } from '@inertiajs/react';

export default function MfaChallenge() {
    return (
        <div className="flex min-h-screen items-center justify-center px-6">
            <div className="w-full max-w-sm space-y-6">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Verify your identity</h1>
                    <p className="mt-2 text-sm text-zinc-500">
                        Enter the current code from your authenticator app or one unused recovery code.
                    </p>
                </div>
                <Form method="post" action="/mfa/challenge" className="space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="code" className="text-sm font-medium">
                                    Authenticator or recovery code
                                </label>
                                <input
                                    id="code"
                                    name="code"
                                    type="text"
                                    inputMode="text"
                                    autoComplete="one-time-code"
                                    required
                                    autoFocus
                                    className="mt-1 w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800"
                                />
                                {errors.code && <p className="mt-1 text-xs text-red-600">{errors.code}</p>}
                            </div>
                            <button
                                disabled={processing}
                                className="w-full rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-white dark:text-zinc-900"
                            >
                                Verify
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
