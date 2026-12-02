import { Link } from '@inertiajs/react';

interface AuditEntry {
    id: number;
    action: string;
    resource_type: string;
    organization_id: number | null;
}

interface Props {
    organizations: number;
    users: number;
    active_subscriptions: number;
    recent_audit: AuditEntry[];
}

export default function Index({ organizations, users, active_subscriptions, recent_audit }: Props) {
    return (
        <div className="mx-auto min-h-screen max-w-3xl px-6 py-10">
            <header className="flex items-center justify-between">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">Platform Admin</h1>
                    <p className="text-sm text-zinc-500">Global operations — requires explicit platform privileges.</p>
                </div>
                <Link href="/admin/audit" className="text-sm text-zinc-500 hover:underline">
                    Audit logs →
                </Link>
            </header>

            <dl className="mt-8 grid grid-cols-3 gap-4">
                {[
                    ['Organizations', organizations],
                    ['Users', users],
                    ['Active / trialing subscriptions', active_subscriptions],
                ].map(([label, value]) => (
                    <div key={label as string} className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800">
                        <dt className="text-xs text-zinc-400">{label}</dt>
                        <dd className="mt-1 text-2xl font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>

            <h2 className="mt-10 font-medium">Recent audit activity</h2>
            {recent_audit.length === 0 ? (
                <p className="mt-3 text-sm text-zinc-400">No audit entries yet.</p>
            ) : (
                <ul className="mt-3 divide-y divide-zinc-100 text-sm dark:divide-zinc-900">
                    {recent_audit.map((entry) => (
                        <li key={entry.id} className="flex justify-between py-2">
                            <span>{entry.action}</span>
                            <span className="text-zinc-400">
                                {entry.resource_type} · org {entry.organization_id ?? '—'}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
