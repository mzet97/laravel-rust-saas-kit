import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import CommandPalette from '../components/CommandPalette';

interface SharedProps {
    auth?: {
        name: string;
        is_platform_admin: boolean;
    } | null;
    active_tenant?: {
        id: number;
        name: string;
        role: string;
    } | null;
}

const nav = [
    { href: '/dashboard', label: 'Dashboard' },
    { href: '/projects', label: 'Projects' },
    { href: '/organizations', label: 'Organizations' },
    { href: '/billing', label: 'Billing & Usage' },
    { href: '/files', label: 'Files' },
    { href: '/workflows', label: 'Workflows' },
    { href: '/notifications', label: 'Notifications' },
    { href: '/settings/api-keys', label: 'API Keys' },
    { href: '/settings/webhooks', label: 'Webhooks' },
    { href: '/ai', label: 'AI Playground' },
    { href: '/profile', label: 'Profile' },
    { href: '/admin', label: 'Platform Admin', adminOnly: true },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage();
    const { url } = page;
    const { auth, active_tenant } = page.props as unknown as SharedProps;

    const visibleNav = nav.filter((item) => !item.adminOnly || auth?.is_platform_admin);

    const openPalette = () => {
        window.dispatchEvent(new CustomEvent('open-command-palette'));
    };

    return (
        <div className="flex min-h-screen bg-zinc-950 text-zinc-100">
            <aside className="hidden w-60 shrink-0 border-r border-zinc-800 px-4 py-6 md:flex md:flex-col">
                <div className="flex items-center justify-between px-2">
                    <Link href="/dashboard" className="font-semibold tracking-tight text-white">
                        SaaS Kit
                    </Link>
                    <button
                        type="button"
                        onClick={openPalette}
                        aria-label="Open quick search"
                        className="rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-xs text-zinc-400 transition hover:border-zinc-700 hover:text-zinc-100"
                    >
                        ⌘K
                    </button>
                </div>

                {active_tenant && (
                    <Link
                        href="/organizations"
                        className="mt-4 block rounded-lg border border-zinc-800 bg-zinc-900/70 px-3 py-2 transition hover:border-zinc-700"
                    >
                        <p className="truncate text-xs font-medium text-zinc-100">{active_tenant.name}</p>
                        <p className="text-[11px] capitalize text-zinc-400">{active_tenant.role}</p>
                    </Link>
                )}

                <nav aria-label="App" className="mt-5 flex-1 space-y-1">
                    {visibleNav.map((item) => {
                        const active = url.startsWith(item.href);
                        return (
                            <Link
                                key={item.href}
                                href={item.href}
                                aria-current={active ? 'page' : undefined}
                                className={`block rounded-md px-2.5 py-1.5 text-sm transition ${
                                    active
                                        ? 'bg-zinc-800 font-medium text-white'
                                        : 'text-zinc-400 hover:bg-zinc-900 hover:text-zinc-100'
                                }`}
                            >
                                {item.label}
                            </Link>
                        );
                    })}
                </nav>

                <Form method="post" action="/logout" className="mt-6 border-t border-zinc-800 pt-4 px-2">
                    <button className="text-sm text-zinc-400 transition hover:text-white hover:underline">
                        Log out
                    </button>
                </Form>
            </aside>

            <div className="min-w-0 flex-1">
                <header className="border-b border-zinc-800 px-4 py-3 md:hidden">
                    <div className="mb-2 flex items-center justify-between">
                        <Link href="/dashboard" className="font-semibold tracking-tight text-white">
                            SaaS Kit
                        </Link>
                        <div className="flex items-center gap-2">
                            {active_tenant && (
                                <Link
                                    href="/organizations"
                                    className="max-w-36 truncate rounded-full border border-zinc-800 bg-zinc-900 px-2.5 py-0.5 text-xs text-zinc-300"
                                >
                                    {active_tenant.name}
                                </Link>
                            )}
                            <button
                                type="button"
                                onClick={openPalette}
                                className="rounded-md border border-zinc-800 bg-zinc-900 px-2 py-0.5 text-xs text-zinc-300"
                            >
                                Search
                            </button>
                        </div>
                    </div>
                    <nav aria-label="App" className="flex flex-wrap gap-1.5">
                        {visibleNav.map((item) => {
                            const active = url.startsWith(item.href);
                            return (
                                <Link
                                    key={item.href}
                                    href={item.href}
                                    aria-current={active ? 'page' : undefined}
                                    className={`rounded-full border px-3 py-1 text-xs transition ${
                                        active
                                            ? 'border-zinc-600 bg-zinc-800 font-medium text-white'
                                            : 'border-zinc-800 text-zinc-400 hover:text-zinc-100'
                                    }`}
                                >
                                    {item.label}
                                </Link>
                            );
                        })}
                    </nav>
                </header>
                {children}
            </div>
            <CommandPalette />
        </div>
    );
}
