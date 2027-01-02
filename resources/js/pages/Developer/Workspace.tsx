import { Link } from '@inertiajs/react';
import type { DashboardProps } from './types';
import { Action, button, Field, field, muted, Panel, price, row, Scopes, Status } from './ui';

export default function Workspace(p: DashboardProps) {
    return (
        <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1.65fr)_minmax(14rem,1fr)]">
            <div className="grid min-w-0 gap-5">
                <Panel title="Installed applications">
                    <p className={muted}>
                        Install public apps from Marketplace. Connect through the external app to authorize API access.
                    </p>
                    {p.installations.length ? (
                        <ul>
                            {p.installations.map((install) => {
                                const release = p.installed_releases.find((r) => r.id === install.release_id);
                                const app = p.installed_apps.find((a) => a.installation_id === install.id);
                                const branch = p.branches.find((b) => b.id === install.branch_id);
                                return (
                                    <li key={install.id} className={row}>
                                        <div className="flex flex-wrap items-center gap-2">
                                            <strong>{app?.name ?? `App #${install.app_id}`}</strong>
                                            <Status value={install.status} />
                                        </div>
                                        <p className={muted}>
                                            Installation #{install.id} ·{' '}
                                            {branch?.name ?? `Branch #${install.branch_id}`} ·{' '}
                                            {app && `${app.environment} · `}Generation {install.generation}
                                        </p>
                                        <p className="text-sm">
                                            {release
                                                ? `Version ${release.version} · API ${release.api_version} · ${price(release.price_minor, release.currency)}`
                                                : `Release #${install.release_id}`}
                                        </p>
                                        <Scopes scopes={install.scopes.split(' ').filter(Boolean)} />
                                        {app?.platform_minor != null && release && (
                                            <p className={muted}>
                                                Billing approved · Developer share {app.developer_minor} · Platform
                                                share {app.platform_minor} (minor units, {release.currency})
                                            </p>
                                        )}
                                        {install.status === 'active' && (
                                            <div className="flex flex-wrap gap-2">
                                                {release &&
                                                    release.price_minor > 0 &&
                                                    app?.environment === 'production' &&
                                                    app.platform_minor == null && (
                                                        <Action
                                                            path={`/developer/installations/${install.id}/billing-approval`}
                                                            label="Approve billing terms"
                                                            confirmation={`Approve ${price(release.price_minor, release.currency)} for installation #${install.id}, release #${release.id}, generation ${install.generation}? This records local billing approval.`}
                                                            payload={{
                                                                release_id: release.id,
                                                                generation: install.generation,
                                                                price_minor: release.price_minor,
                                                                currency: release.currency,
                                                            }}
                                                            success={(receipt) =>
                                                                typeof receipt.developer_minor === 'number' &&
                                                                typeof receipt.platform_minor === 'number'
                                                                    ? `Billing terms approved. Developer share ${receipt.developer_minor}, platform share ${receipt.platform_minor} (minor units, ${release.currency}).`
                                                                    : 'Billing terms approved.'
                                                            }
                                                        />
                                                    )}
                                                <Action
                                                    path={`/developer/installations/${install.id}`}
                                                    method="DELETE"
                                                    label="Uninstall"
                                                    confirmation={`Uninstall #${install.id} from ${branch?.name ?? 'this branch'} and remove its access?`}
                                                    success="Installation removed."
                                                />
                                            </div>
                                        )}
                                    </li>
                                );
                            })}
                        </ul>
                    ) : (
                        <p className={muted}>No installations in this organization.</p>
                    )}
                </Panel>
                <Panel title="Action approvals">
                    {p.proposals.length ? (
                        <ul>
                            {p.proposals.map((proposal) => (
                                <li key={proposal.id} className={row}>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <strong className="break-all">{proposal.action}</strong>
                                        <Status value={proposal.status} />
                                    </div>
                                    <p className={muted}>
                                        Proposal #{proposal.id} · Installation #{proposal.installation_id} ·{' '}
                                        {proposal.created_at}
                                    </p>
                                    <p className="text-sm text-zinc-300">Requested input</p>
                                    <pre className="max-h-72 overflow-auto whitespace-pre-wrap break-all rounded-lg bg-zinc-950 p-3 text-xs">
                                        {JSON.stringify(proposal.input, null, 2)}
                                    </pre>
                                    {proposal.status === 'pending' && (
                                        <div className="flex flex-wrap gap-2">
                                            {(['approve', 'deny'] as const).map((decision) => (
                                                <Action
                                                    key={decision}
                                                    path={`/developer/actions/${proposal.id}/decision`}
                                                    label={decision === 'approve' ? 'Approve action' : 'Deny action'}
                                                    payload={{ decision }}
                                                    confirmation={`${decision === 'approve' ? 'Approve' : 'Deny'} ${proposal.action} for installation #${proposal.installation_id} with the displayed input?`}
                                                />
                                            ))}
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>No action proposals to review.</p>
                    )}
                </Panel>
                <Panel title="Extensions">
                    {p.extensions.length ? (
                        <ul>
                            {p.extensions.map((extension) => (
                                <li key={extension.id} className={row}>
                                    <a
                                        href={`/developer/extensions/${extension.id}/launch`}
                                        className="break-words text-sm font-medium underline underline-offset-4"
                                    >
                                        Launch {extension.label}
                                    </a>
                                    <p className={muted}>
                                        {extension.point} · Installation #{extension.installation_id}
                                    </p>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>No extensions available.</p>
                    )}
                </Panel>
            </div>
            <div className="grid min-w-0 gap-5">
                <Panel title="Branches">
                    {p.branches.length ? (
                        <ul className="divide-y divide-zinc-800">
                            {p.branches.map((b) => (
                                <li key={b.id} className="flex flex-wrap justify-between gap-2 py-2 text-sm">
                                    <span className="break-words">{b.name}</span>
                                    <code className="text-zinc-400">#{b.id}</code>
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>Create a branch for your first installation.</p>
                    )}
                    <Action
                        path="/developer/branches"
                        label="Create branch"
                        payload={(data) => ({ name: data.get('name') })}
                    >
                        <Field label="Branch name">
                            <input className={field} name="name" maxLength={120} required />
                        </Field>
                    </Action>
                </Panel>
                {p.enrolled && (
                    <Panel title="Test tenants">
                        <p className={muted}>
                            Create a sandbox, switch to its organization and add a branch to test a development client.
                        </p>
                        {p.sandboxes.length > 0 && (
                            <ul>
                                {p.sandboxes.map((s) => (
                                    <li key={s.organization_id} className="text-sm">
                                        Organization #{s.organization_id}
                                    </li>
                                ))}
                            </ul>
                        )}
                        <Action
                            path="/developer/sandboxes"
                            label="Create sandbox"
                            payload={(data) => ({ name: data.get('name') })}
                        >
                            <Field label="Sandbox name">
                                <input className={field} name="name" required maxLength={120} />
                            </Field>
                        </Action>
                        <Link href="/organizations" className={button}>
                            Switch organization
                        </Link>
                    </Panel>
                )}
            </div>
        </div>
    );
}
