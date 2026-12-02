import { Link } from '@inertiajs/react';

interface Capability {
    name: string;
    framework: string;
    edition: string;
    status: string;
    description: string;
    used_in: string;
}

interface Props {
    capabilities: Capability[];
    flag_states: { early_access: boolean; beta_workflows: boolean } | null;
}

const statusStyle: Record<string, string> = {
    available: 'bg-emerald-100 text-emerald-700 dark:bg-emerald-950 dark:text-emerald-300',
    in_progress: 'bg-amber-100 text-amber-700 dark:bg-amber-950 dark:text-amber-300',
    planned: 'bg-zinc-100 text-zinc-500 dark:bg-zinc-900',
};

function Group({ title, note, items }: { title: string; note: string; items: Capability[] }) {
    if (items.length === 0) return null;
    return (
        <section className="mt-12">
            <h2 className="text-xl font-semibold tracking-tight">{title}</h2>
            <p className="mt-1 text-sm text-zinc-500">{note}</p>
            <div className="mt-5 grid gap-4 sm:grid-cols-2">
                {items.map((c) => (
                    <article key={c.name} className="rounded-xl border border-zinc-200 p-5 dark:border-zinc-800">
                        <div className="flex items-start justify-between gap-3">
                            <h3 className="font-medium">{c.name}</h3>
                            <span className={`shrink-0 rounded-full px-2 py-0.5 text-xs ${statusStyle[c.status]}`}>
                                {c.status.replace('_', ' ')}
                            </span>
                        </div>
                        <p className="mt-1 text-xs text-zinc-400">Framework: {c.framework}</p>
                        <p className="mt-2 text-sm text-zinc-500">{c.description}</p>
                        <p className="mt-3 text-xs text-zinc-400">
                            In this kit: <span className="text-zinc-500">{c.used_in}</span>
                        </p>
                    </article>
                ))}
            </div>
        </section>
    );
}

export default function Features({ capabilities, flag_states }: Props) {
    return (
        <div className="mx-auto min-h-screen max-w-5xl px-6 py-10">
            <header className="flex items-center justify-between">
                <div>
                    <h1 className="text-3xl font-semibold tracking-tight">Every framework capability, mapped</h1>
                    <p className="mt-2 max-w-2xl text-sm text-zinc-500">
                        This page is generated from the kit's capability catalog (also at{' '}
                        <code className="text-xs">GET /api/capabilities</code>). A capability is marked{' '}
                        <strong>available</strong> only when it is implemented and covered by automated tests —
                        everything else is honestly labeled in progress or planned, per edition. Deep dives live in the
                        documentation.
                    </p>
                </div>
                <Link href="/" className="shrink-0 text-sm text-zinc-500 hover:underline">
                    ← Home
                </Link>
            </header>

            <section className="mt-8 rounded-xl border border-zinc-200 p-5 dark:border-zinc-800">
                <h2 className="font-medium">Live demo: native feature flags</h2>
                {flag_states ? (
                    <p className="mt-2 text-sm text-zinc-500">
                        Resolved for your account just now by Laravel's feature-flag store:{' '}
                        <code className="text-xs">early_access = {String(flag_states.early_access)}</code>,{' '}
                        <code className="text-xs">beta_workflows = {String(flag_states.beta_workflows)}</code>. Both
                        default to off until an operator activates them — flags control rollout, never billing rights.
                    </p>
                ) : (
                    <p className="mt-2 text-sm text-zinc-500">
                        <Link href="/login" className="underline">
                            Log in
                        </Link>{' '}
                        to see feature flags resolved live for your account.
                    </p>
                )}
            </section>

            <Group
                title="Community edition (free, MIT)"
                note="A useful standalone starter: auth, typed models, Inertia frontend, queue jobs, CLI and Docker."
                items={capabilities.filter((c) => c.edition === 'Community')}
            />
            <Group
                title="Pro edition (planned commercial release)"
                note="Multi-tenancy, billing, workflows, admin and the automation suite. Not yet sold — nothing here charges you."
                items={capabilities.filter((c) => c.edition === 'Pro')}
            />
        </div>
    );
}
