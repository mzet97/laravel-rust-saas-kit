import { useEffect, useState } from 'react';
import type { DashboardProps, Listing } from './types';
import { Action, button, field, Field, muted, Panel, price, request, row, Scopes } from './ui';

type Tenant = Pick<DashboardProps, 'organization' | 'branches' | 'installations' | 'installed_apps'>;
function MarketplaceInstall({ item, tenant }: { item: Listing; tenant: Tenant }) {
    const [selected, setSelected] = useState('');
    const branch = tenant.branches.find((b) => String(b.id) === selected);
    const prior = tenant.installations.find(
        (i) =>
            i.app_id === item.app_id &&
            i.branch_id === branch?.id &&
            tenant.installed_apps.some((a) => a.installation_id === i.id && a.environment === 'production'),
    );
    if (!item.client_id) return null;
    if (!tenant.branches.length) return <p className={muted}>Create a branch before installing.</p>;
    return (
        <div className="grid gap-2">
            <Field label={'Install in ' + tenant.organization.name}>
                <select className={field} value={selected} onChange={(e) => setSelected(e.target.value)}>
                    <option value="">Choose a branch</option>
                    {tenant.branches.map((b) => (
                        <option key={b.id} value={b.id}>
                            {b.name} (#{b.id})
                        </option>
                    ))}
                </select>
            </Field>
            {branch && (
                <Action
                    key={branch.id}
                    path="/developer/marketplace/installations"
                    label={prior ? 'Review and replace installation' : 'Review and install'}
                    confirmation={`Install ${item.name} v${item.version} for ${tenant.organization.name} / ${branch.name} (#${branch.id})?
Permissions: ${item.scopes}
${price(item.price_minor, item.currency)}. ${item.price_minor > 0 ? 'Billing requires separate approval. ' : ''}No token will be issued.${prior ? ' Existing access and billing approval will be reset.' : ''}`}
                    payload={{
                        organization_id: tenant.organization.id,
                        branch_id: branch.id,
                        release_id: item.release_id,
                        generation: prior?.generation ?? 0,
                        client_id: item.client_id,
                        name: item.name,
                        scopes: item.scopes,
                        price_minor: item.price_minor,
                        currency: item.currency,
                        api_version: item.api_version,
                        version: item.version,
                        decision: 'approve',
                    }}
                    success="Installed. Connect through the publisher to authorize API access."
                />
            )}
        </div>
    );
}

function DirectoryList({ review, tenant }: { review: boolean; tenant?: Tenant }) {
    const [search, setSearch] = useState('');
    const [cursors, setCursors] = useState([0]);
    const [revision, setRevision] = useState(0);
    const [result, setResult] = useState<{ rows: Listing[]; next: number | null } | null>(null);
    const [error, setError] = useState('');
    const after = cursors[cursors.length - 1];
    useEffect(() => {
        const controller = new AbortController();
        setResult(null);
        setError('');
        async function load() {
            const key = review ? 'reviews' : 'apps';
            const data = await request(
                `/developer/${review ? 'reviews' : 'marketplace'}?after=${after}${search ? '&q=' + encodeURIComponent(search) : ''}`,
                'GET',
                undefined,
                controller.signal,
            );
            if (!Array.isArray(data[key])) throw new Error('Unable to read this list.');
            if (!controller.signal.aborted)
                setResult({
                    rows: data[key] as Listing[],
                    next: typeof data.next_after === 'number' ? data.next_after : null,
                });
        }
        void load().catch((err: unknown) => {
            if (!controller.signal.aborted) setError(err instanceof Error ? err.message : 'Unable to load this list.');
        });
        return () => controller.abort();
    }, [after, revision, review, search]);
    return (
        <Panel title={review ? 'Release review queue' : 'Marketplace'}>
            <p className={muted}>
                {review
                    ? 'Review the requested permissions and release terms before approving publication.'
                    : 'Install a reviewed release here. Connect through the publisher for API access before approving billing.'}
            </p>
            {!review && (
                <form
                    className="flex items-end gap-2"
                    onSubmit={(event) => {
                        event.preventDefault();
                        setCursors([0]);
                        const term = new FormData(event.currentTarget).get('q');
                        setSearch(typeof term === 'string' ? term.trim() : '');
                    }}
                >
                    <Field label="Find public apps">
                        <input
                            type="search"
                            name="q"
                            maxLength={100}
                            className={field}
                            placeholder="Name or description"
                        />
                    </Field>
                    <button className={button} type="submit">
                        Search
                    </button>
                </form>
            )}
            {error ? (
                <div>
                    <p role="alert" className="mb-2 text-sm text-red-300">
                        {error}
                    </p>
                    <button className={button} onClick={() => setRevision(revision + 1)}>
                        Retry
                    </button>
                </div>
            ) : !result ? (
                <p role="status" className={muted}>
                    Loading releases…
                </p>
            ) : result.rows.length === 0 ? (
                <p className={muted}>{review ? 'No releases awaiting review.' : 'No public releases on this page.'}</p>
            ) : (
                <ul>
                    {result.rows.map((item) => (
                        <li key={item.release_id} className={row}>
                            <h3 className="break-words font-semibold">{item.name}</h3>
                            <p className={muted}>
                                App #{item.app_id} · Version {item.version} · Release #{item.release_id} · API{' '}
                                {item.api_version}
                            </p>
                            <p className="break-words text-sm">{item.description}</p>
                            <Scopes scopes={item.scopes.split(' ').filter(Boolean)} />
                            <p className="text-sm">{price(item.price_minor, item.currency)}</p>
                            {!review && tenant && (
                                <MarketplaceInstall key={tenant.organization.id} item={item} tenant={tenant} />
                            )}
                            {!review && item.install_url?.startsWith('https://') && (
                                <a
                                    href={item.install_url}
                                    rel="noreferrer noopener"
                                    referrerPolicy="no-referrer"
                                    className={button}
                                >
                                    Connect via OAuth at {new URL(item.install_url).host}
                                </a>
                            )}
                            {item.client_id && (
                                <p className={muted}>
                                    Production client{' '}
                                    <code className="select-all break-all text-zinc-200">{item.client_id}</code>
                                </p>
                            )}
                            {review && (
                                <div className="flex flex-wrap gap-2">
                                    {['approve', 'reject'].map((decision) => (
                                        <Action
                                            key={decision}
                                            path={`/developer/releases/${item.release_id}/review`}
                                            payload={{ decision }}
                                            label={decision === 'approve' ? 'Approve release' : 'Reject release'}
                                            confirmation={`${decision === 'approve' ? 'Approve' : 'Reject'} version ${item.version} of ${item.name}?`}
                                            done={() => setRevision((n) => n + 1)}
                                        />
                                    ))}
                                </div>
                            )}
                        </li>
                    ))}
                </ul>
            )}
            <div className="flex flex-wrap gap-2">
                {cursors.length > 1 && (
                    <button className={button} onClick={() => setCursors(cursors.slice(0, -1))}>
                        Previous page
                    </button>
                )}
                {result?.next != null && (
                    <button
                        className={button}
                        onClick={() => {
                            if (result.next != null) setCursors([...cursors, result.next]);
                        }}
                    >
                        Next page
                    </button>
                )}
            </div>
        </Panel>
    );
}
export default function Directory({ is_admin, ...tenant }: DashboardProps) {
    const [revision, setRevision] = useState(0);
    const [target, setTarget] = useState('');
    const [status, setStatus] = useState('suspended');
    return (
        <div className="grid items-start gap-5 xl:grid-cols-2">
            <DirectoryList key={`market-${revision}`} review={false} tenant={tenant} />
            {is_admin && (
                <div className="grid min-w-0 gap-5">
                    <DirectoryList key={`reviews-${revision}`} review />
                    <Panel title="Application suspension">
                        <p className={muted}>
                            Suspension invalidates credentials and installation access. After reinstatement, the
                            publisher must rotate credentials and tenants must grant access again.
                        </p>
                        <Action
                            label="Apply status"
                            path={`/developer/apps/${target}/suspension`}
                            payload={{ status }}
                            done={() => setRevision((n) => n + 1)}
                            confirmation={`Set app #${target} to ${status}?`}
                        >
                            <Field label="Application ID">
                                <input
                                    name="app_id"
                                    type="number"
                                    min="1"
                                    max={Number.MAX_SAFE_INTEGER}
                                    className={field}
                                    required
                                    value={target}
                                    onChange={(e) => setTarget(e.target.value)}
                                />
                            </Field>
                            <Field label="New status">
                                <select
                                    name="status"
                                    value={status}
                                    onChange={(e) => setStatus(e.target.value)}
                                    className={field}
                                >
                                    <option value="suspended">Suspended</option>
                                    <option value="active">Active</option>
                                </select>
                            </Field>
                        </Action>
                    </Panel>
                </div>
            )}
        </div>
    );
}
