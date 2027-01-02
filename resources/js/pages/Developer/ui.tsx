import { router } from '@inertiajs/react';
import { useRef, useState, type FormEvent, type ReactNode } from 'react';

export const button =
    'inline-flex items-center justify-center rounded-lg border border-zinc-700 px-3 py-2 text-sm font-medium text-zinc-200 hover:border-zinc-500 hover:bg-zinc-800 disabled:opacity-50';
export const primary =
    'inline-flex items-center justify-center rounded-lg bg-zinc-100 px-3 py-2 text-sm font-semibold text-zinc-950 hover:bg-white disabled:opacity-50';
export const field =
    'block w-full min-w-0 rounded-lg border border-zinc-700 bg-zinc-950 px-3 py-2 text-sm text-zinc-100';
export const muted = 'text-sm text-zinc-400';
export const row = 'space-y-2 border-t border-zinc-800 py-4 first:border-t-0';

export function Panel({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="min-w-0 space-y-4 rounded-xl border border-zinc-800 bg-zinc-900/40 p-5">
            <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
            {children}
        </section>
    );
}

export function Field({ label, children }: { label: string; children: ReactNode }) {
    return (
        <label className="grid min-w-0 gap-1.5 text-sm text-zinc-300">
            {label}
            {children}
        </label>
    );
}

export function Status({ value }: { value: string }) {
    return (
        <span className="inline-flex rounded-full border border-zinc-700 px-2 py-0.5 text-xs text-zinc-300">
            {value}
        </span>
    );
}

export function price(amount: number, currency: string) {
    return amount === 0 ? 'Free' : `${amount} minor units (${currency})`;
}

type Payload = Record<string, unknown>;
export async function request(path: string, method = 'GET', body?: Payload, signal?: AbortSignal): Promise<Payload> {
    const headers = new Headers({ Accept: 'application/json' });
    if (method !== 'GET') {
        const token = document.cookie
            .split(';')
            .map((part) => part.trim())
            .find((part) => part.startsWith('XSRF-TOKEN='));
        if (token) headers.set('X-XSRF-TOKEN', decodeURIComponent(token.slice('XSRF-TOKEN='.length)));
        headers.set('Content-Type', 'application/json');
    }
    const response = await fetch(path, {
        method,
        headers,
        credentials: 'same-origin',
        mode: 'same-origin',
        redirect: 'error',
        cache: 'no-store',
        body: body === undefined ? undefined : JSON.stringify(body),
        signal,
    });
    if (!response.ok) {
        const messages: Record<number, string> = {
            401: 'Sign in again and retry.',
            403: 'Your account does not have permission for this operation.',
            404: 'This record is no longer available in your organization.',
            409: 'The record changed or conflicts with an existing record. Refresh and check its current state.',
            419: 'Your session expired. Reload the page and try again.',
            422: 'Check the values and try again.',
            429: 'Too many requests. Wait a moment and retry.',
        };
        throw new Error(messages[response.status] ?? `The request failed (HTTP ${response.status}).`);
    }
    return response.status === 204 ? {} : ((await response.json()) as Payload);
}

type ActionProps = {
    path: string;
    method?: 'POST' | 'DELETE';
    payload?: Payload | ((data: FormData) => Payload);
    label: string;
    confirmation?: string;
    children?: ReactNode;
    done?: (response: Payload) => void;
    success?: string | ((response: Payload) => string);
    emphasized?: boolean;
};
export function Action({
    path,
    method = 'POST',
    payload,
    label,
    confirmation,
    children,
    done,
    success,
    emphasized,
}: ActionProps) {
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');
    const [notice, setNotice] = useState('');
    const lock = useRef(false);
    async function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        if (lock.current || (confirmation && !window.confirm(confirmation))) return;
        const form = event.currentTarget;
        const data = new FormData(form);
        lock.current = true;
        setBusy(true);
        setError('');
        setNotice('');
        try {
            const body = typeof payload === 'function' ? payload(data) : payload;
            const result = await request(path, method, body ?? (method === 'DELETE' ? undefined : {}));
            done?.(result);
            form.reset();
            setNotice(typeof success === 'function' ? success(result) : (success ?? 'Saved.'));
            router.reload({ onFinish: unlock });
        } catch (err) {
            setError(err instanceof Error ? err.message : 'Request failed. Check your connection and retry.');
            unlock();
        }
    }
    function unlock() {
        lock.current = false;
        setBusy(false);
    }
    return (
        <form onSubmit={(event) => void submit(event)} className="min-w-0">
            <fieldset disabled={busy} className={children ? 'grid min-w-0 gap-4' : 'min-w-0'}>
                {children}
                <div>
                    <button type="submit" className={emphasized ? primary : button}>
                        {busy ? 'Saving…' : label}
                    </button>
                </div>
            </fieldset>
            {error && (
                <p role="alert" className="mt-2 text-sm text-red-300">
                    {error}
                </p>
            )}
            <p role="status" className="text-sm text-emerald-300">
                {notice}
            </p>
        </form>
    );
}
export function Scopes({ scopes }: { scopes: string[] }) {
    return (
        <ul aria-label="Permissions" className="flex flex-wrap gap-1.5">
            {scopes.map((scope) => (
                <li
                    className="max-w-full break-all rounded bg-zinc-800 px-2 py-1 font-mono text-xs text-zinc-200"
                    key={scope}
                >
                    {scope}
                </li>
            ))}
        </ul>
    );
}
