import { useEffect, useRef, useState } from 'react';
import type { App, DashboardProps, Release } from './types';
import { Action, button, field, Field, muted, Panel, price, row, Scopes, Status } from './ui';

function ReleaseRow({ app, release }: { app: App; release: Release }) {
    const canSubmit = app.visibility === 'public' && release.status === 'draft';
    const canPublish = app.visibility === 'private' ? release.status === 'draft' : release.status === 'approved';
    return (
        <li className={row}>
            <div className="flex flex-wrap items-center gap-2">
                <strong>Version {release.version}</strong>
                <Status value={release.status} />
            </div>
            <p className={muted}>
                Release #{release.id} · API {release.api_version} · {price(release.price_minor, release.currency)}
            </p>
            <p className="break-words text-sm">{release.description}</p>
            <Scopes scopes={release.scopes.split(' ').filter(Boolean)} />
            {app.status === 'active' && canSubmit && (
                <Action label="Submit for review" path={`/developer/releases/${release.id}/submission`} />
            )}
            {app.status === 'active' && canPublish && (
                <Action
                    label="Publish release"
                    confirmation={`Publish version ${release.version} of ${app.name}?`}
                    path={`/developer/apps/${app.id}/releases/${release.id}/publish`}
                />
            )}
        </li>
    );
}

function ReleaseForm({ app, scopes, next }: { app: App; scopes: string[]; next: number }) {
    return (
        <details className="rounded-lg border border-zinc-800 p-3">
            <summary className="cursor-pointer text-sm font-medium">Draft release</summary>
            <div className="mt-4">
                <Action
                    label="Create draft"
                    emphasized
                    path={`/developer/apps/${app.id}/releases`}
                    payload={(d) => ({
                        version: Number(d.get('version')),
                        api_version: d.get('api_version'),
                        description: d.get('description'),
                        scopes: d.getAll('scope').map(String).sort().join(' '),
                        price_minor: Number(d.get('price_minor')),
                        currency: (d.get('currency') as string).toUpperCase(),
                    })}
                >
                    <div className="grid gap-3 sm:grid-cols-2">
                        <Field label="Version number">
                            <input
                                name="version"
                                type="number"
                                min="1"
                                max={Number.MAX_SAFE_INTEGER}
                                defaultValue={next}
                                required
                                className={field}
                            />
                        </Field>
                        <Field label="API version">
                            <select name="api_version" className={field}>
                                <option>v1</option>
                                <option>v2</option>
                            </select>
                        </Field>
                    </div>
                    <Field label="Release description">
                        <textarea required name="description" maxLength={1000} className={field} />
                    </Field>
                    <fieldset>
                        <legend className="mb-2 text-sm text-zinc-300">Release permissions</legend>
                        <div className="grid gap-2 sm:grid-cols-2">
                            {scopes.map((scope) => (
                                <label key={scope} className="flex items-center gap-2 break-all font-mono text-xs">
                                    <input type="checkbox" name="scope" value={scope} />
                                    {scope}
                                </label>
                            ))}
                        </div>
                    </fieldset>
                    <div className="grid gap-3 sm:grid-cols-2">
                        <Field label="Price in minor units">
                            <input
                                type="number"
                                name="price_minor"
                                min="0"
                                max={Number.MAX_SAFE_INTEGER}
                                defaultValue="0"
                                required
                                className={field}
                            />
                        </Field>
                        <Field label="Currency">
                            <input
                                name="currency"
                                required
                                minLength={3}
                                maxLength={3}
                                pattern="[a-zA-Z]{3}"
                                defaultValue="USD"
                                className={field}
                            />
                        </Field>
                    </div>
                </Action>
            </div>
        </details>
    );
}

type Credential = { id: string; secret: string };
function SecretDialog({ value, dismiss }: { value: Credential; dismiss: () => void }) {
    const dialog = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        dialog.current?.showModal();
        window.addEventListener('pagehide', dismiss);
        return () => window.removeEventListener('pagehide', dismiss);
    }, [dismiss]);
    return (
        <dialog
            ref={dialog}
            aria-labelledby="secret-title"
            onClose={dismiss}
            className="fixed inset-0 m-auto w-[min(92vw,30rem)] rounded-xl border border-zinc-700 bg-zinc-900 p-6 text-zinc-100 backdrop:bg-black/75"
        >
            <h2 id="secret-title" className="text-lg font-semibold">
                Save your client secret
            </h2>
            <p className="my-3 text-sm text-zinc-300">
                Store this value in your app’s secret manager. Closing this window hides the secret.
            </p>
            <dl className="grid gap-3">
                <div>
                    <dt className={muted}>Client ID</dt>
                    <dd className="select-all break-all font-mono text-sm">{value.id}</dd>
                </div>
                <div>
                    <dt className={muted}>One-time client secret</dt>
                    <dd className="select-all break-all rounded bg-zinc-950 p-3 font-mono text-sm">{value.secret}</dd>
                </div>
            </dl>
            <button type="button" onClick={dismiss} className={button + ' mt-4'}>
                Close secret
            </button>
        </dialog>
    );
}

export default function Applications(p: DashboardProps) {
    const [selected, select] = useState<number | null>(null);
    const [credential, setCredential] = useState<Credential | null>(null);
    const app = p.apps.find((item) => item.id === selected) ?? p.apps[0];
    function showCredential(result: Record<string, unknown>) {
        if (typeof result.client_id !== 'string' || typeof result.client_secret !== 'string')
            throw new Error('The response did not include a client secret. Check the client before retrying.');
        setCredential({ id: result.client_id, secret: result.client_secret });
    }
    if (!p.enrolled)
        return (
            <Panel title="Developer account">
                <p className={muted}>
                    Enroll your account in {p.organization.name} to register apps and manage releases.
                </p>
                <Action path="/developer/accounts" label="Enroll as a developer" emphasized />
            </Panel>
        );
    const releases = p.releases.filter((item) => item.app_id === app?.id);
    const clients = p.clients.filter((item) => item.app_id === app?.id);
    return (
        <div className="grid items-start gap-5 xl:grid-cols-[minmax(13rem,1fr)_minmax(0,2.3fr)]">
            <Panel title="Your applications">
                {p.apps.length ? (
                    <ul className="grid gap-1">
                        {p.apps.map((item) => (
                            <li key={item.id}>
                                <button
                                    type="button"
                                    onClick={() => select(item.id)}
                                    aria-pressed={app?.id === item.id}
                                    className="w-full rounded-lg border border-transparent p-2 text-start text-sm hover:bg-zinc-800 aria-pressed:border-zinc-700 aria-pressed:bg-zinc-800"
                                >
                                    <strong className="block break-words">{item.name}</strong>
                                    <span className={muted}>
                                        {item.visibility} · {item.kind}
                                    </span>
                                </button>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className={muted}>No apps registered yet.</p>
                )}
                <details open={!p.apps.length || undefined}>
                    <summary className="cursor-pointer text-sm font-medium">Register an application</summary>
                    <div className="mt-4">
                        <Action
                            label="Create application"
                            path="/developer/apps"
                            emphasized
                            payload={(data) => Object.fromEntries(data)}
                            done={(result) => {
                                if (typeof result.id === 'number') select(result.id);
                            }}
                        >
                            <Field label="Application name">
                                <input name="name" required maxLength={120} className={field} />
                            </Field>
                            <Field label="Visibility">
                                <select className={field} name="visibility">
                                    <option value="private">Private</option>
                                    <option value="public">Public</option>
                                </select>
                            </Field>
                            <Field label="Application kind">
                                <select className={field} name="kind">
                                    <option value="service">Service</option>
                                    <option value="agent">Agent</option>
                                </select>
                            </Field>
                        </Action>
                    </div>
                </details>
            </Panel>
            {app && (
                <div key={app.id} className="grid min-w-0 gap-5">
                    <header>
                        <div className="flex flex-wrap items-center gap-2">
                            <h2 className="break-words text-xl font-semibold">{app.name}</h2>
                            <Status value={app.status} />
                        </div>
                        <p className={muted}>
                            App #{app.id} · {app.visibility} · {app.kind}
                        </p>
                    </header>
                    <Panel title="Releases">
                        {app.status === 'active' && (
                            <ReleaseForm
                                app={app}
                                scopes={p.scope_names}
                                next={Math.max(0, ...releases.map((r) => r.version)) + 1}
                            />
                        )}
                        {releases.length ? (
                            <ul>
                                {releases.map((release) => (
                                    <ReleaseRow key={release.id} app={app} release={release} />
                                ))}
                            </ul>
                        ) : (
                            <p className={muted}>No release versions yet.</p>
                        )}
                    </Panel>
                    <Panel title="OAuth clients">
                        {clients.length > 0 && (
                            <p className={muted}>
                                Start installation or upgrade from your app using its client ID, a release ID, a branch
                                ID and PKCE.
                            </p>
                        )}
                        <ul>
                            {clients.map((client) => (
                                <li key={client.id} className={row}>
                                    <div className="flex flex-wrap items-center gap-2">
                                        <strong className="capitalize">{client.environment}</strong>
                                        <span className={muted}>Generation {client.generation}</span>
                                    </div>
                                    <dl className="text-sm">
                                        <dt className={muted}>Client ID</dt>
                                        <dd className="select-all break-all font-mono">{client.client_id}</dd>
                                        <dt className={'mt-2 ' + muted}>Callback URL</dt>
                                        <dd className="break-all">{client.redirect_uri}</dd>
                                    </dl>
                                    {app.status === 'active' && (
                                        <div className="flex flex-wrap gap-2">
                                            <Action
                                                path={`/developer/clients/${client.id}/rotate`}
                                                label="Rotate secret"
                                                confirmation={`Rotate the ${client.environment} secret and invalidate its codes and tokens?`}
                                                done={showCredential}
                                            />
                                            <Action
                                                path={`/developer/clients/${client.id}/revoke`}
                                                label="Revoke tokens"
                                                confirmation={`Invalidate outstanding codes and access tokens for this ${client.environment} client?`}
                                            />
                                        </div>
                                    )}
                                </li>
                            ))}
                        </ul>
                        {!clients.length && <p className={muted}>No credentials issued.</p>}
                        {app.status === 'active' && clients.length < 2 && (
                            <details>
                                <summary className="cursor-pointer text-sm font-medium">Add OAuth client</summary>
                                <div className="mt-4">
                                    <Action
                                        label="Create client"
                                        path="/developer/clients"
                                        emphasized
                                        payload={(data) => ({ app_id: app.id, ...Object.fromEntries(data) })}
                                        done={showCredential}
                                    >
                                        <Field label="Client environment">
                                            <select className={field} name="environment">
                                                {['development', 'production']
                                                    .filter(
                                                        (env) => !clients.some((client) => client.environment === env),
                                                    )
                                                    .map((env) => (
                                                        <option key={env}>{env}</option>
                                                    ))}
                                            </select>
                                        </Field>
                                        <Field label="Callback URL">
                                            <input
                                                className={field}
                                                type="url"
                                                name="redirect_uri"
                                                maxLength={2048}
                                                required
                                            />
                                        </Field>
                                        <p className={muted}>Use HTTPS, or HTTP on 127.0.0.1 for development.</p>
                                    </Action>
                                </div>
                            </details>
                        )}
                    </Panel>
                </div>
            )}
            {credential && <SecretDialog value={credential} dismiss={() => setCredential(null)} />}
        </div>
    );
}
