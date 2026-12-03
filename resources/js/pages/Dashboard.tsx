import { Form, Link, router } from '@inertiajs/react';

import AppLayout from '../layouts/AppLayout';
import { useEcho } from '@laravel/echo-react';

import { plural, t, type Locale } from '../i18n';

interface Project {
    id: number;
    name: string;
    status: string;
}

interface Props {
    name: string;
    projects: Project[];
    organization_id?: number;
    locale?: Locale;
}

export default function Dashboard({ name, projects, organization_id, locale = 'en-US' }: Props) {
    // Live updates (SPEC-020): reload when the organization channel
    // reports a new project or member. Guests never reach this page.
    useEcho(organization_id ? `organizations.${organization_id}` : 'noop', 'ProjectCreated', () => {
        if (organization_id) router.reload({ only: ['projects'] });
    });
    return (
        <AppLayout>
            <div className="mx-auto max-w-3xl px-6 py-10">
                <header className="flex items-center justify-between">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{t(locale, 'dashboard')}</h1>
                        <p className="text-sm text-zinc-500">
                            {t(locale, 'welcomeBack')}, {name}.
                        </p>
                    </div>
                    <nav className="flex items-center gap-4 text-sm text-zinc-500">
                        <Link href="/organizations" className="hover:underline">
                            Organizations
                        </Link>
                        <Link href="/ai" className="hover:underline">
                            AI Playground
                        </Link>
                        <Link href="/profile" className="hover:underline">
                            Profile
                        </Link>
                    </nav>
                </header>

                <section className="mt-8">
                    <div className="flex items-center justify-between">
                        <h2 className="font-medium">
                            {t(locale, 'yourProjects')} ·{' '}
                            {plural(locale, projects.length, {
                                one: t(locale, 'projectsCountOne'),
                                other: t(locale, 'projectsCountOther'),
                            })}
                        </h2>
                        <Link href="/projects" className="text-sm text-zinc-500 hover:underline">
                            {t(locale, 'manageProjects')} →
                        </Link>
                    </div>
                    {projects.length === 0 ? (
                        <p className="mt-4 rounded-xl border border-dashed border-zinc-200 p-8 text-center text-sm text-zinc-400 dark:border-zinc-800">
                            {t(locale, 'noProjects')}{' '}
                            <Link href="/projects" className="underline">
                                Create one
                            </Link>
                        </p>
                    ) : (
                        <ul className="mt-4 divide-y divide-zinc-100 dark:divide-zinc-900">
                            {projects.map((project) => (
                                <li key={project.id} className="flex items-center justify-between py-3">
                                    <span className="font-medium">{project.name}</span>
                                    <span className="rounded-full bg-zinc-100 px-2 py-0.5 text-xs text-zinc-500 dark:bg-zinc-900">
                                        {project.status}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>
            </div>
        </AppLayout>
    );
}
