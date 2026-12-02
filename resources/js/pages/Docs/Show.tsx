import { Link } from '@inertiajs/react';

import { topics as registry } from '../../docs/registry';

interface TopicMeta {
    slug: string;
    group: string;
    title: string;
}

interface Props {
    topics: TopicMeta[];
    current: string;
}

const groups = ['Getting Started', 'Core Concepts', 'Commerce', 'Operations', 'Reference'];

export default function Show({ topics, current }: Props) {
    const topic = registry.find((t) => t.slug === current) ?? registry[0];
    const index = topics.findIndex((t) => t.slug === topic.slug);
    const prev = index > 0 ? topics[index - 1] : null;
    const next = index >= 0 && index < topics.length - 1 ? topics[index + 1] : null;

    return (
        <div className="min-h-screen">
            <header className="border-b border-zinc-100 dark:border-zinc-900">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-6 py-4">
                    <Link href="/" className="font-semibold tracking-tight">
                        Laravel Rust SaaS Kit
                    </Link>
                    <nav className="flex gap-5 text-sm text-zinc-500">
                        <Link href="/features" className="hover:text-zinc-900 dark:hover:text-white">
                            Features
                        </Link>
                        <Link href="/docs" className="font-medium text-zinc-900 dark:text-white">
                            Docs
                        </Link>
                        <Link href="/dashboard" className="hover:text-zinc-900 dark:hover:text-white">
                            Demo
                        </Link>
                    </nav>
                </div>
            </header>

            <div className="mx-auto grid max-w-7xl gap-10 px-6 py-8 lg:grid-cols-[220px_minmax(0,1fr)_200px]">
                <aside className="hidden lg:block">
                    <nav aria-label="Documentation" className="sticky top-8 space-y-6">
                        {groups.map((group) => (
                            <div key={group}>
                                <p className="text-xs font-semibold tracking-wider text-zinc-400 uppercase">{group}</p>
                                <ul className="mt-2 space-y-1">
                                    {topics
                                        .filter((t) => t.group === group)
                                        .map((t) => (
                                            <li key={t.slug}>
                                                <Link
                                                    href={`/docs/${t.slug}`}
                                                    className={`block rounded-md px-2 py-1 text-sm ${
                                                        t.slug === topic.slug
                                                            ? 'bg-zinc-100 font-medium text-zinc-900 dark:bg-zinc-900 dark:text-white'
                                                            : 'text-zinc-500 hover:text-zinc-900 dark:hover:text-white'
                                                    }`}
                                                >
                                                    {t.title}
                                                </Link>
                                            </li>
                                        ))}
                                </ul>
                            </div>
                        ))}
                    </nav>
                </aside>

                <main className="min-w-0">
                    <nav aria-label="Breadcrumb" className="text-xs text-zinc-400">
                        <Link href="/docs" className="hover:underline">
                            Docs
                        </Link>{' '}
                        / {topic.group} / <span className="text-zinc-600 dark:text-zinc-300">{topic.title}</span>
                    </nav>

                    <h1 className="mt-3 text-3xl font-semibold tracking-tight">{topic.title}</h1>
                    <p className="mt-2 text-zinc-500">{topic.description}</p>

                    <nav aria-label="Topics" className="mt-6 flex flex-wrap gap-2 lg:hidden">
                        {topics.map((t) => (
                            <Link
                                key={t.slug}
                                href={`/docs/${t.slug}`}
                                className={`rounded-full border px-3 py-1 text-xs ${
                                    t.slug === topic.slug
                                        ? 'border-zinc-900 font-medium dark:border-white'
                                        : 'border-zinc-200 text-zinc-500 dark:border-zinc-800'
                                }`}
                            >
                                {t.title}
                            </Link>
                        ))}
                    </nav>

                    <article className="mt-8 space-y-4 text-[15px] leading-7 text-zinc-600 dark:text-zinc-400 [&_code]:rounded [&_code]:bg-zinc-100 [&_code]:px-1 [&_code]:py-0.5 [&_code]:text-[13px] dark:[&_code]:bg-zinc-900 [&_h3]:mt-10 [&_h3]:scroll-mt-8 [&_h3]:text-lg [&_h3]:font-semibold [&_h3]:text-zinc-900 dark:[&_h3]:text-zinc-50 [&_pre]:overflow-x-auto [&_pre]:rounded-xl [&_pre]:bg-zinc-950 [&_pre]:p-4 [&_pre]:text-[13px] [&_pre]:leading-6 [&_pre]:text-zinc-100 [&_pre_code]:bg-transparent [&_pre_code]:p-0">
                        {topic.body}
                    </article>

                    <nav
                        aria-label="Pagination"
                        className="mt-14 grid gap-3 border-t border-zinc-100 pt-6 sm:grid-cols-2 dark:border-zinc-900"
                    >
                        {prev ? (
                            <Link
                                href={`/docs/${prev.slug}`}
                                className="rounded-xl border border-zinc-200 p-4 dark:border-zinc-800"
                            >
                                <span className="text-xs text-zinc-400">Previous</span>
                                <span className="mt-1 block font-medium">← {prev.title}</span>
                            </Link>
                        ) : (
                            <span />
                        )}
                        {next && (
                            <Link
                                href={`/docs/${next.slug}`}
                                className="rounded-xl border border-zinc-200 p-4 text-right dark:border-zinc-800"
                            >
                                <span className="text-xs text-zinc-400">Next</span>
                                <span className="mt-1 block font-medium">{next.title} →</span>
                            </Link>
                        )}
                    </nav>
                </main>

                <aside className="hidden xl:block">
                    <nav aria-label="On this page" className="sticky top-8">
                        <p className="text-xs font-semibold tracking-wider text-zinc-400 uppercase">On this page</p>
                        <ul className="mt-2 space-y-1">
                            {topic.toc.map((item) => (
                                <li key={item.id}>
                                    <a
                                        href={`#${item.id}`}
                                        className="text-sm text-zinc-500 hover:text-zinc-900 dark:hover:text-white"
                                    >
                                        {item.label}
                                    </a>
                                </li>
                            ))}
                        </ul>
                    </nav>
                </aside>
            </div>
        </div>
    );
}
