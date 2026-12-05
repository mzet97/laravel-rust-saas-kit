import { useEffect, useState } from 'react';

import { detectLocale, locales, saveLocale, t, type Locale } from '../i18n';

interface Props {
    laravelVersion: string;
    capability_total: number;
    capability_available: number;
    repo_url: string;
    demo_url: string;
}

const MIT_HIGHLIGHTS = [
    {
        topic: 'License',
        detail: 'MIT License (OSI-approved)',
        note: '100% open source — use, modify, distribute, and ship commercial SaaS products freely.',
    },
    {
        topic: 'Cost & royalties',
        detail: 'US$0 forever',
        note: 'No paid editions, no revenue thresholds, no donation obligations.',
    },
    {
        topic: 'Control & ownership',
        detail: 'Full source on GitHub',
        note: 'No DRM, no license server, no phone-home. Your app never depends on our infrastructure.',
    },
];

const SKIP_LIST = [
    ['Authentication & sessions', 'Register, login, verification, password reset — already wired and tested.'],
    ['Organizations & RBAC', 'Multi-tenancy with membership-proven isolation and five roles.'],
    ['Billing that activates itself', 'Stripe hosted checkout; signed webhooks drive the subscription state machine.'],
    ['Usage metering', 'Idempotent per-tenant counters with plan limits enforced before calls.'],
    ['Durable workflows', 'Onboarding, trials, export and deletion that survive worker restarts.'],
    ['Admin, audit & API keys', 'Platform console, append-only audit trail, hashed keys shown exactly once.'],
];

const CODE_SAMPLE = `// Steps persist; the sleep survives restarts.
#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`;

export default function Welcome({ laravelVersion, capability_total, capability_available, repo_url, demo_url }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
    };

    const sourceHref = repo_url || 'https://github.com/mzet97/laravel-rust-saas-kit';

    return (
        <div className="min-h-screen bg-[#0F172A] font-sans text-slate-50 antialiased">
            <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                <span className="font-semibold tracking-tight">Laravel Rust SaaS Kit</span>
                <nav className="flex items-center gap-5 text-sm text-slate-400" aria-label="Main">
                    <a href="/features" className="hover:text-white">
                        Features
                    </a>
                    <a href="/docs" className="hover:text-white">
                        Docs
                    </a>
                    <a href={demo_url} className="hover:text-white">
                        Live demo
                    </a>
                    <label className="sr-only" htmlFor="locale">
                        Language
                    </label>
                    <select
                        id="locale"
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="rounded-md border border-slate-700 bg-transparent px-2 py-1 text-xs"
                    >
                        {locales.map((l) => (
                            <option key={l.id} value={l.id}>
                                {l.label}
                            </option>
                        ))}
                    </select>
                </nav>
            </header>

            <main className="mx-auto max-w-6xl px-6">
                {/* Asymmetric hero: copy left, real code right. */}
                <section className="grid items-center gap-10 py-14 lg:grid-cols-5">
                    <div className="lg:col-span-3">
                        <p className="text-xs font-medium tracking-widest text-slate-400 uppercase">
                            Built on Laravel for Rust v{laravelVersion} · Independent product, not affiliated with the
                            Laravel team
                        </p>
                        <h1 className="mt-4 text-4xl font-semibold tracking-tight sm:text-5xl">
                            Ship your SaaS in Rust. Skip rebuilding the foundations.
                        </h1>
                        <p className="mt-4 max-w-xl text-slate-400">
                            {t(locale, 'tagline')} Auth, organizations, billing, durable workflows, admin and an AI
                            gateway — {capability_available} of {capability_total} capabilities implemented and covered
                            by automated tests, running in the live demo.
                        </p>
                        <div className="mt-8 flex flex-wrap gap-3">
                            <a
                                href={demo_url}
                                className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                            >
                                {t(locale, 'viewDemo')}
                            </a>
                            <a
                                href={sourceHref}
                                className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                            >
                                View on GitHub (MIT)
                            </a>
                        </div>
                        <p className="mt-4 text-xs text-slate-500">
                            Demo account: demo@example.com · Release benchmark: p95 5.99 ms over 900 requests, 0
                            failures (lightweight endpoints — scope in benchmarks/).
                        </p>
                    </div>
                    <div className="lg:col-span-2">
                        <div className="rounded-xl border border-slate-700 bg-[#1B2336] shadow-2xl">
                            <div className="border-b border-slate-700 px-4 py-2 font-mono text-xs text-slate-400">
                                src/workflows/onboard_user.rs
                            </div>
                            <pre className="overflow-x-auto p-4 font-mono text-[11px] leading-6 text-slate-300">
                                {CODE_SAMPLE}
                            </pre>
                        </div>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">What you don’t rebuild</h2>
                    <dl className="mt-8 grid gap-x-10 gap-y-6 sm:grid-cols-2">
                        {SKIP_LIST.map(([title, body]) => (
                            <div key={title}>
                                <dt className="font-medium text-slate-100">{title}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{body}</dd>
                            </div>
                        ))}
                    </dl>
                    <p className="mt-8 text-sm text-slate-400">
                        Every item is verifiable: see the{' '}
                        <a href="/features" className="text-green-400 underline">
                            capability matrix
                        </a>
                        , the{' '}
                        <a href="/docs" className="text-green-400 underline">
                            documentation
                        </a>
                        , or run it in the{' '}
                        <a href="/dashboard" className="text-green-400 underline">
                            live demo
                        </a>
                        .
                    </p>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">100% Open Source (MIT License)</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
                        The entire codebase ships under the OSI-approved MIT License — free for personal and commercial
                        applications, with zero royalties, no revenue restrictions, and no paid edition gates.
                    </p>
                    <div className="mt-8 overflow-x-auto">
                        <table className="w-full min-w-lg text-left text-sm">
                            <thead>
                                <tr className="border-b border-slate-700 text-slate-400">
                                    <th className="py-2 pr-4 font-medium">Policy</th>
                                    <th className="py-2 pr-4 font-medium">Terms</th>
                                    <th className="py-2 font-medium">What it means</th>
                                </tr>
                            </thead>
                            <tbody>
                                {MIT_HIGHLIGHTS.map((row) => (
                                    <tr key={row.topic} className="border-b border-slate-800">
                                        <td className="py-3 pr-4 font-mono text-slate-100">{row.topic}</td>
                                        <td className="py-3 pr-4 font-mono text-green-400">{row.detail}</td>
                                        <td className="py-3 text-slate-400">{row.note}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Build it yourself, or start here</h2>
                    <div className="mt-8 grid gap-8 sm:grid-cols-2">
                        <div>
                            <h3 className="font-medium text-slate-300">From scratch</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-400">
                                <li>Weeks of auth, tenancy and billing glue before your first feature.</li>
                                <li>Webhook signature, idempotency and state bugs discovered in production.</li>
                                <li>Security surface you must audit alone, tenant by tenant.</li>
                            </ul>
                        </div>
                        <div>
                            <h3 className="font-medium text-green-400">With this kit</h3>
                            <ul className="mt-3 list-disc space-y-2 pl-5 text-sm leading-6 text-slate-300">
                                <li>97 automated tests covering tenancy, billing, workflows and security gates.</li>
                                <li>
                                    Stripe proven end-to-end in sandbox: checkout paid, webhooks signed, plan activated.
                                </li>
                                <li>Customer modules live outside the core — upgrades stay possible.</li>
                            </ul>
                        </div>
                    </div>
                </section>

                <section id="early-access" className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Get the kit</h2>
                    <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
                        Clone the repository directly from GitHub under the MIT License or install the prebuilt{' '}
                        <code className="font-mono text-slate-200">saas-kit</code> CLI from GitHub Releases.
                    </p>
                    <div className="mt-6 flex flex-wrap gap-3">
                        <a
                            href={sourceHref}
                            className="rounded-lg bg-[#22C55E] px-5 py-2.5 text-sm font-semibold text-[#0F172A] hover:bg-green-400"
                        >
                            Clone on GitHub (MIT)
                        </a>
                        <a
                            href="/docs/getting-the-kit"
                            className="rounded-lg border border-slate-600 px-5 py-2.5 text-sm font-medium hover:border-slate-400"
                        >
                            Quickstart guide
                        </a>
                    </div>
                </section>

                <section className="border-t border-slate-800 py-14">
                    <h2 className="text-2xl font-semibold tracking-tight">Questions</h2>
                    <dl className="mt-6 space-y-6">
                        {[
                            [
                                'Is it really 100% open source?',
                                'Yes — the entire codebase is licensed under the standard OSI-approved MIT License, with zero royalties or revenue restrictions.',
                            ],
                            [
                                'What do I pay to start or scale?',
                                'Nothing. Build and ship commercial SaaS products freely with zero royalties or licensing fees.',
                            ],
                            [
                                'Can I see it working first?',
                                'Yes — the live demo runs a real production SaaS built on top of this kit.',
                            ],
                            [
                                'What if Laravel for Rust changes?',
                                'The kit pins laravel-rust 0.1.4 and documents its upgrade guides; customer code stays outside the core.',
                            ],
                        ].map(([q, a]) => (
                            <div key={q}>
                                <dt className="font-medium">{q}</dt>
                                <dd className="mt-1 text-sm leading-6 text-slate-400">{a}</dd>
                            </div>
                        ))}
                    </dl>
                </section>
            </main>

            <footer className="border-t border-slate-800 py-6 text-center text-xs text-slate-500">
                Laravel Rust SaaS Kit — 100% Open Source under the MIT License. Independent project, not affiliated with
                the Laravel team.
            </footer>
        </div>
    );
}
