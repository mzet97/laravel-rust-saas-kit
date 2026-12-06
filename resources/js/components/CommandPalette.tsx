import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

interface Results {
    projects: { id: number; name: string }[];
    files: { id: number; name: string }[];
    organizations: { id: number; name: string }[];
}

const EMPTY: Results = { projects: [], files: [], organizations: [] };

/** Ctrl+K / ⌘K palette over the tenant-filtered /search endpoint (session auth). */
export default function CommandPalette() {
    const [open, setOpen] = useState(false);
    const [query, setQuery] = useState('');
    const [loading, setLoading] = useState(false);
    const [results, setResults] = useState<Results>(EMPTY);
    const inputRef = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const onKey = (e: KeyboardEvent) => {
            if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
                e.preventDefault();
                setOpen((v) => !v);
            }
            if (e.key === 'Escape') setOpen(false);
        };
        const onOpen = () => setOpen(true);
        window.addEventListener('keydown', onKey);
        window.addEventListener('open-command-palette', onOpen);
        return () => {
            window.removeEventListener('keydown', onKey);
            window.removeEventListener('open-command-palette', onOpen);
        };
    }, []);

    useEffect(() => {
        if (open) inputRef.current?.focus();
    }, [open]);

    useEffect(() => {
        const trimmed = query.trim();
        if (!open || trimmed.length < 2) {
            setResults(EMPTY);
            setLoading(false);
            return;
        }
        const controller = new AbortController();
        setLoading(true);
        const timer = setTimeout(async () => {
            try {
                const res = await fetch(`/search?q=${encodeURIComponent(trimmed)}`, {
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                if (res.ok) setResults(await res.json());
            } catch (error) {
                if ((error as Error).name !== 'AbortError') {
                    setResults(EMPTY);
                }
            } finally {
                if (!controller.signal.aborted) setLoading(false);
            }
        }, 200);
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [open, query]);

    if (!open) return null;

    const go = (href: string) => {
        setOpen(false);
        router.visit(href);
    };

    const groups: [string, { id: number; name: string }[], string][] = [
        ['Projects', results.projects, '/projects'],
        ['Files', results.files, '/files'],
        ['Organizations', results.organizations, '/organizations'],
    ];
    const hasResults = groups.some(([, items]) => items.length > 0);
    const trimmed = query.trim();

    return (
        <div
            className="fixed inset-0 z-50 flex items-start justify-center bg-black/70 px-4 pt-24 backdrop-blur-xs"
            role="dialog"
            aria-modal="true"
            aria-label="Command palette"
            onClick={() => setOpen(false)}
        >
            <div
                className="w-full max-w-lg rounded-xl border border-zinc-800 bg-zinc-950 text-zinc-100 shadow-2xl"
                onClick={(e) => e.stopPropagation()}
            >
                <label className="sr-only" htmlFor="palette-input">
                    Search projects, files and organizations
                </label>
                <input
                    id="palette-input"
                    ref={inputRef}
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Search projects, files, organizations…"
                    className="w-full rounded-t-xl border-b border-zinc-800 bg-transparent px-4 py-3 text-sm text-zinc-100 placeholder:text-zinc-500 outline-none"
                />
                <div className="max-h-80 overflow-y-auto p-2">
                    {loading && <p className="px-2 py-4 text-center text-xs text-zinc-400">Searching…</p>}
                    {!loading &&
                        groups.map(([label, items, href]) =>
                            items.length > 0 ? (
                                <div key={label} className="mb-2">
                                    <p className="px-2 py-1 text-xs font-medium tracking-wide text-zinc-400 uppercase">
                                        {label}
                                    </p>
                                    {items.map((item) => (
                                        <button
                                            key={item.id}
                                            type="button"
                                            onClick={() => go(href)}
                                            className="block w-full rounded-md px-2 py-1.5 text-left text-sm text-zinc-100 hover:bg-zinc-800"
                                        >
                                            {item.name}
                                        </button>
                                    ))}
                                </div>
                            ) : null,
                        )}
                    {!loading && trimmed.length >= 2 && !hasResults && (
                        <p className="px-2 py-3 text-center text-sm text-zinc-400">No results in your organizations.</p>
                    )}
                    {trimmed.length < 2 && (
                        <p className="px-2 py-3 text-center text-xs text-zinc-500">
                            Type at least 2 characters · Esc to close
                        </p>
                    )}
                </div>
            </div>
        </div>
    );
}
