import { Form, Head } from '@inertiajs/react';
import AppLayout from '../../layouts/AppLayout';
import { button, muted, Panel, price, primary } from './ui';

interface Props {
    consent_id: string;
    app_id: number;
    app_name: string;
    organization_id: number;
    organization_name: string;
    branch_id: number;
    branch_name: string;
    release_id: number;
    version: number;
    price_minor: number;
    currency: string;
    environment: string;
    redirect_uri: string;
    api_version: string;
    kind: string;
    scopes: string[];
}
const explanations: Record<string, string> = {
    'installation.read': 'Read details of this installation.',
    'actions.invoke': 'Request registered business actions for this branch.',
    'events.manage': 'Manage event subscriptions and read delivery logs for this installation.',
    'events.read': 'Receive events when approved actions complete for this installation.',
    'extensions.read': 'Read registered extensions and redeem embedded launch tickets.',
    'extensions.write': 'Register and remove embedded content for this installation.',
};
export default function Consent(p: Props) {
    const facts = [
        ['Organization', `${p.organization_name} (#${p.organization_id})`],
        ['Branch', `${p.branch_name} (#${p.branch_id})`],
        ['Application', `${p.kind} · #${p.app_id}`],
        ['Environment', p.environment],
        ['Release', `Version ${p.version} (#${p.release_id}) · API ${p.api_version}`],
        ['Release price', price(p.price_minor, p.currency)],
    ];
    return (
        <AppLayout>
            <Head title="Review app access" />
            <div className="mx-auto grid max-w-2xl gap-5 px-4 py-8 sm:px-8 sm:py-12">
                <header className="space-y-2">
                    <h1 className="text-3xl font-semibold tracking-tight">Review app access</h1>
                    <p className={muted}>
                        <strong className="break-words text-zinc-100">{p.app_name}</strong> is requesting access to this
                        branch. Approving replaces the permissions of any previous grant for this installation.
                    </p>
                </header>
                <Panel title="Installation details">
                    <dl className="grid gap-4 sm:grid-cols-2">
                        {facts.map(([term, value]) => (
                            <div key={term}>
                                <dt className={muted}>{term}</dt>
                                <dd className="break-words text-sm font-medium">{value}</dd>
                            </div>
                        ))}
                    </dl>
                    {p.price_minor > 0 && p.environment === 'production' && (
                        <p className={muted}>A billing manager approves the price separately after installation.</p>
                    )}
                </Panel>
                <Panel title="Requested permissions">
                    {p.scopes.length ? (
                        <ul className="divide-y divide-zinc-800">
                            {p.scopes.map((scope) => (
                                <li key={scope} className="py-2">
                                    <code className="break-all text-sm">{scope}</code>
                                    {explanations[scope] && <p className={muted}>{explanations[scope]}</p>}
                                </li>
                            ))}
                        </ul>
                    ) : (
                        <p className={muted}>No scopes requested.</p>
                    )}
                </Panel>
                <div>
                    <p className={muted}>After your decision, your browser returns to</p>
                    <code className="break-all text-sm">{p.redirect_uri}</code>
                </div>
                <Form method="post" action="/developer/authorize">
                    {({ processing, errors }) => (
                        <>
                            <input type="hidden" name="consent_id" value={p.consent_id} />
                            <div className="flex flex-wrap gap-3">
                                <button
                                    disabled={processing}
                                    type="submit"
                                    name="decision"
                                    value="deny"
                                    className={button}
                                >
                                    Deny access
                                </button>
                                <button
                                    disabled={processing}
                                    type="submit"
                                    name="decision"
                                    value="approve"
                                    className={primary}
                                >
                                    Approve access
                                </button>
                            </div>
                            {Object.keys(errors).length > 0 && (
                                <p role="alert" className="mt-2 text-sm text-red-300">
                                    This consent request could not be completed. Restart authorization from the app.
                                </p>
                            )}
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
