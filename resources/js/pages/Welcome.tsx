import { useEffect, useState } from 'react';

import { detectLocale, locales, saveLocale, t, type Locale } from '../i18n';

interface Props {
    laravelVersion: string;
}

const plans = [
    {
        name: 'Community build',
        price: 'Free',
        note: 'Open source + donation clause',
        features: [
            'Auth & dashboard',
            'React + Inertia + Tailwind',
            'Projects example module',
            'Docker local stack',
            'saas-kit CLI (setup, doctor, make:module)',
        ],
    },
    {
        name: 'Full build',
        price: 'Free',
        note: 'Same open-source license',
        features: [
            'Everything in Community',
            'Organizations & multi-tenancy',
            'RBAC, billing (Stripe), entitlements',
            'Durable workflows, admin, audit',
        ],
    },
    {
        name: 'Startup',
        price: 'Free',
        note: 'Same open-source license',
        features: ['Everything in Developer', 'Team licensing', 'Priority updates'],
    },
    {
        name: 'Scale',
        price: 'Free',
        note: 'Same open-source license',
        features: ['Everything in Team', 'Multi-project licensing', 'Agency support'],
    },
];

export default function Welcome({ laravelVersion }: Props) {
    const [locale, setLocale] = useState<Locale>('en-US');

    useEffect(() => {
        setLocale(detectLocale());
    }, []);

    const changeLocale = (next: Locale) => {
        setLocale(next);
        saveLocale(next);
    };

    return (
        <div className="min-h-screen bg-white text-zinc-900 dark:bg-zinc-950 dark:text-zinc-50">
            <header className="mx-auto flex max-w-6xl items-center justify-between px-6 py-5">
                <span className="font-semibold tracking-tight">Laravel Rust SaaS Kit</span>
                <nav className="flex gap-5 text-sm text-zinc-500">
                    <a href="#features" className="hover:text-zinc-900 dark:hover:text-white">
                        Features
                    </a>
                    <a href="#pricing" className="hover:text-zinc-900 dark:hover:text-white">
                        Pricing
                    </a>
                    <a href="/features" className="hover:text-zinc-900 dark:hover:text-white">
                        Features
                    </a>
                    <a href="/docs" className="hover:text-zinc-900 dark:hover:text-white">
                        Docs
                    </a>
                    <a href="#early-access" className="hover:text-zinc-900 dark:hover:text-white">
                        Early Access
                    </a>
                    <a href="/projects" className="hover:text-zinc-900 dark:hover:text-white">
                        Demo
                    </a>
                    <label className="sr-only" htmlFor="locale">
                        Language
                    </label>
                    <select
                        id="locale"
                        value={locale}
                        onChange={(e) => changeLocale(e.target.value as Locale)}
                        className="rounded-md border border-zinc-200 bg-transparent px-2 py-1 text-xs dark:border-zinc-800"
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
                <section className="py-16 text-center">
                    <p className="text-xs font-medium tracking-widest text-zinc-400 uppercase">
                        Built on Laravel for Rust v{laravelVersion} · Independent product, not affiliated with the
                        Laravel team
                    </p>
                    <h1 className="mx-auto mt-4 max-w-3xl text-4xl font-semibold tracking-tight sm:text-5xl">
                        {t(locale, 'tagline')}
                    </h1>
                    <p className="mx-auto mt-4 max-w-2xl text-zinc-500">
                        Auth, organizations, billing, durable workflows, and admin — a commercial starter kit on typed
                        Rust, ready to extend with your own modules.
                    </p>
                    <div className="mt-8 flex justify-center gap-3">
                        <a
                            href="#early-access"
                            className="rounded-lg bg-zinc-900 px-5 py-2.5 text-sm font-medium text-white dark:bg-white dark:text-zinc-900"
                        >
                            {t(locale, 'earlyAccess')}
                        </a>
                        <a
                            href="/projects"
                            className="rounded-lg border border-zinc-200 px-5 py-2.5 text-sm font-medium dark:border-zinc-800"
                        >
                            {t(locale, 'viewDemo')}
                        </a>
                    </div>
                </section>

                <section id="features" className="grid gap-4 pb-16 sm:grid-cols-3">
                    {[
                        ['Typed Rust core', 'Compile-time checked models, queries, and workflows on Laravel for Rust.'],
                        [
                            'Commercial foundations',
                            'Billing, entitlements, and usage metering designed for real SaaS pricing. Status: roadmap (Pro).',
                        ],
                        [
                            'Upgrade-safe',
                            'Community data migrates to Pro tenants without a rewrite. Upgrade path documented and tested.',
                        ],
                    ].map(([title, body]) => (
                        <article key={title} className="rounded-xl border border-zinc-200 p-5 dark:border-zinc-800">
                            <h2 className="font-medium">{title}</h2>
                            <p className="mt-2 text-sm text-zinc-500">{body}</p>
                        </article>
                    ))}
                </section>

                <section id="pricing" className="pb-16">
                    <h2 className="text-center text-2xl font-semibold tracking-tight">Pricing</h2>
                    <p className="mt-2 text-center text-sm text-zinc-500">
                        Open source with one rule: in months where revenue from apps built with the kit exceeds
                        US$10,000, you donate 1% of that month's gross revenue to the project. Below that, it is simply
                        free. No charges are made here.
                    </p>
                    <div className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        {plans.map((plan) => (
                            <article
                                key={plan.name}
                                className="rounded-xl border border-zinc-200 p-5 dark:border-zinc-800"
                            >
                                <h3 className="font-medium">{plan.name}</h3>
                                <p className="mt-1 text-xl font-semibold">{plan.price}</p>
                                <p className="text-xs text-zinc-400">{plan.note}</p>
                                <ul className="mt-4 space-y-1.5 text-sm text-zinc-500">
                                    {plan.features.map((f) => (
                                        <li key={f}>• {f}</li>
                                    ))}
                                </ul>
                            </article>
                        ))}
                    </div>
                </section>

                <section id="early-access" className="mx-auto max-w-xl pb-20 text-center">
                    <h2 className="text-2xl font-semibold tracking-tight">Early Access</h2>
                    <p className="mt-2 text-sm text-zinc-500">
                        Leave your email to be notified at launch. This demo stores nothing — wire it to your provider
                        before going live.
                    </p>
                    <form className="mt-6 flex gap-2" onSubmit={(e) => e.preventDefault()}>
                        <label className="sr-only" htmlFor="ea-email">
                            Email
                        </label>
                        <input
                            id="ea-email"
                            type="email"
                            required
                            placeholder="you@company.com"
                            className="w-full rounded-lg border border-zinc-200 px-3 py-2 text-sm dark:border-zinc-800 dark:bg-zinc-900"
                        />
                        <button className="shrink-0 rounded-lg bg-zinc-900 px-4 py-2 text-sm font-medium text-white dark:bg-white dark:text-zinc-900">
                            Notify me
                        </button>
                    </form>
                </section>
            </main>

            <footer className="border-t border-zinc-100 py-6 text-center text-xs text-zinc-400 dark:border-zinc-900">
                Laravel Rust SaaS Kit — open source with a revenue donation clause (1% above US$10,000/month; draft,
                legal review pending).
            </footer>
        </div>
    );
}
