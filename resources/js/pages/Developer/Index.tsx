import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';
import AppLayout from '../../layouts/AppLayout';
import Applications from './Applications';
import Directory from './Directory';
import Workspace from './Workspace';
import type { DashboardProps } from './types';
import { button, muted, Panel, row } from './ui';

const sections = ['Applications', 'Installations', 'Marketplace', 'Activity'] as const;
function Activity(p: DashboardProps) {
    return (
        <div className="grid gap-5">
            <div className="grid items-start gap-5 xl:grid-cols-2">
                <Panel title="Installation usage">
                    {p.usage.length ? (
                        <ul>
                            {p.usage.map((u) => (
                                <li key={u.installation_id} className={row}>
                                    <strong className="text-sm">Installation #{u.installation_id}</strong>
                                    <p className="text-sm tabular-nums">
                                        {u.total} total · {u.denied} denied · {u.requests} in last recorded minute
                                    </p>
                                    <p className={muted}>Updated {u.updated_at}</p>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>No API traffic recorded for this organization.</p>
                    )}
                </Panel>
                <Panel title="Publisher usage">
                    {p.publisher_usage.length ? (
                        <ul>
                            {p.publisher_usage.map((u) => (
                                <li key={u.app_id} className={row}>
                                    <strong className="text-sm">
                                        {p.apps.find((a) => a.id === u.app_id)?.name ?? `App #${u.app_id}`}
                                    </strong>
                                    <p className="text-sm tabular-nums">
                                        {u.active_installs} active installations · {u.total} total · {u.denied} denied
                                    </p>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>No publisher usage recorded.</p>
                    )}
                </Panel>
            </div>
            <Panel title="Webhook deliveries">
                {p.deliveries.length ? (
                    <ol className="divide-y divide-zinc-800">
                        {p.deliveries.map((delivery, index) => (
                            <li key={index} className="flex flex-wrap items-center justify-between gap-2 py-3 text-sm">
                                <div>
                                    <strong className="break-all">{delivery.topic}</strong>
                                    <p className={muted}>
                                        Installation #{delivery.installation_id} · {delivery.updated_at}
                                    </p>
                                </div>
                                <p className="tabular-nums">
                                    {delivery.status} · Attempts {delivery.attempts}
                                    {delivery.response_code != null && ` · HTTP ${delivery.response_code}`}
                                </p>
                            </li>
                        ))}
                    </ol>
                ) : (
                    <p className={muted}>No deliveries for active installations.</p>
                )}
            </Panel>
            <Panel title="Audit log">
                {p.activity.length ? (
                    <ol className="divide-y divide-zinc-800">
                        {p.activity.map((event, index) => (
                            <li
                                key={index}
                                className="flex flex-wrap items-baseline justify-between gap-2 py-3 text-sm"
                            >
                                <div>
                                    <p className="break-words font-medium">{event.action}</p>
                                    <p className={muted}>
                                        {event.resource_type} {event.resource_id != null && `#${event.resource_id}`}
                                    </p>
                                </div>
                                <time className={muted}>{event.created_at}</time>
                            </li>
                        ))}
                    </ol>
                ) : (
                    <p className={muted}>No platform activity yet.</p>
                )}
            </Panel>
        </div>
    );
}

function Dashboard(p: DashboardProps) {
    const [section, setSection] = useState<(typeof sections)[number]>('Applications');
    const pending = p.proposals.filter((proposal) => proposal.status === 'pending').length;
    return (
        <div className="mx-auto grid w-full max-w-6xl gap-6 px-4 py-8 sm:px-8">
            <header className="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <Link href="/organizations" className="text-sm text-zinc-400 hover:underline">
                        {p.organization.name} · #{p.organization.id}
                    </Link>
                    <h1 className="mt-1 text-3xl font-semibold tracking-tight">Developer dashboard</h1>
                </div>
                <a className={button} href="/api/platform/openapi.json">
                    OpenAPI schema
                </a>
            </header>
            <nav
                aria-label="Developer dashboard sections"
                className="flex flex-wrap gap-x-4 gap-y-1 border-b border-zinc-800"
            >
                {sections.map((name) => (
                    <button
                        key={name}
                        type="button"
                        aria-current={section === name ? 'page' : undefined}
                        onClick={() => setSection(name)}
                        className="border-b-2 border-transparent py-2.5 text-sm font-medium text-zinc-400 hover:text-zinc-100 aria-[current=page]:border-emerald-400 aria-[current=page]:text-zinc-100"
                    >
                        {name}
                        {name === 'Installations' && pending > 0 && (
                            <span className="ml-2 rounded bg-amber-950 px-1.5 py-0.5 text-xs text-amber-200">
                                {pending} pending
                            </span>
                        )}
                    </button>
                ))}
            </nav>
            {section === 'Applications' && <Applications {...p} />}
            {section === 'Installations' && <Workspace {...p} />}
            {section === 'Marketplace' && <Directory {...p} />}
            {section === 'Activity' && <Activity {...p} />}
        </div>
    );
}
export default function Index(p: DashboardProps) {
    return (
        <AppLayout>
            <Head title="Developer dashboard" />
            <Dashboard key={p.organization.id} {...p} />
        </AppLayout>
    );
}
