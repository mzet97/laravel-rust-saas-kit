import { Link } from '@inertiajs/react';

const sections: { id: string; title: string; body: React.ReactNode }[] = [
    {
        id: 'getting-started',
        title: 'Getting Started',
        body: (
            <>
                <p>
                    Prerequisites: Rust 1.99+, Node 22/24, Docker. Clone the kit, then run{' '}
                    <code>docker compose up -d postgres redis minio mailpit</code> (in a distrobox, prefix with{' '}
                    <code>distrobox-host-exec</code>), <code>cargo run --bin saas-kit -- setup</code> to create{' '}
                    <code>.env</code>, <code>cargo run --bin saas-kit -- doctor</code> to verify toolchain, config,
                    database, Redis and storage, <code>cargo run --bin laravel-rust-saas-kit -- migrate</code>, and
                    finally <code>cargo run --bin laravel-rust-saas-kit</code> plus <code>npm run build</code>. The app
                    serves on port 8000.
                </p>
                <p>
                    Demo routes: <code>/</code> landing, <code>/features</code> capability showcase, <code>/docs</code>{' '}
                    this page, <code>/register</code> and <code>/login</code> for auth, then <code>/dashboard</code>,{' '}
                    <code>/projects</code> and <code>/organizations</code> when signed in. Health checks live at{' '}
                    <code>/health/live</code> and <code>/health/ready</code>.
                </p>
            </>
        ),
    },
    {
        id: 'architecture',
        title: 'Architecture',
        body: (
            <>
                <p>
                    A modular monolith on the official Laravel Rust skeleton: one codebase, one PostgreSQL database,
                    separate HTTP / queue / scheduler processes from the same artifact — no microservices. Explicit
                    boundaries separate the SaaS Core, Community modules, Pro modules, Customer modules, the removable
                    Projects example, and framework adapters. Buyers extend through documented extension points without
                    editing the core.
                </p>
                <p>
                    Development is spec-driven: <code>.specify/memory/constitution.md</code> governs, specs under{' '}
                    <code>specs/</code> are detailed just-in-time per milestone, and every requirement traces to code
                    and tests in <code>docs/requirements-traceability.md</code>.
                </p>
            </>
        ),
    },
    {
        id: 'identity',
        title: 'Identity & Sessions',
        body: (
            <p>
                Registration with unique, lower-cased e-mail, login with intended redirects, logout that clears Inertia
                history, and session guards provided by the framework. Passwords are bcrypt-hashed by{' '}
                <code>create!</code>; the plain text never reaches the database. API clients authenticate with bearer
                tokens whose SHA-256 hash is all that is stored.
            </p>
        ),
    },
    {
        id: 'tenancy',
        title: 'Multi-Tenancy, Organizations & RBAC',
        body: (
            <>
                <p>
                    Shared database, shared schema, tenant discriminator. A tenant is resolved only from a proven
                    membership — never from a client-supplied id — and foreign tenants are answered 404 so existence
                    never leaks. The organization switcher stores the active tenant in the session; dashboard and
                    projects follow it.
                </p>
                <p>
                    Roles: owner, admin, billing, member, viewer. Every mutation checks permissions in the backend
                    (hiding a button is not a control). Owners invite members by e-mail with hashed, expiring,
                    single-use tokens; role changes and removals require <code>members.manage</code>; ownership transfer
                    swaps roles and the owner pointer together, and the last owner can never be demoted or removed.
                </p>
            </>
        ),
    },
    {
        id: 'billing',
        title: 'Billing, Plans & Subscriptions',
        body: (
            <>
                <p>
                    Money is integer minor units with an explicit currency — never floats. Plans (Free, Starter,
                    Professional, Business, Enterprise demos) define limits (<code>users.max</code>,{' '}
                    <code>projects.max</code>, <code>api.requests.monthly</code>) and switches. Subscriptions persist
                    with an explicit state machine (trialing, active, past_due, paused, canceled, expired) and reject
                    illegal transitions with 422.
                </p>
                <p>
                    Payments sit behind a <code>PaymentProvider</code> boundary. Until Stripe sandbox credentials are
                    configured, only the fake provider runs locally — and it is hard-forbidden when{' '}
                    <code>APP_ENV=production</code>. The app never touches card data; hosted checkout is the planned
                    integration.
                </p>
            </>
        ),
    },
    {
        id: 'metering',
        title: 'Entitlements & Usage Metering',
        body: (
            <p>
                RBAC answers “may this user act?”, entitlements answer “did the organization contract it?”, metering
                answers “is capacity left?”. Consumption is recorded idempotently (unique idempotency keys) into
                per-tenant period counters; creating a project through the API meters <code>api.requests.monthly</code>{' '}
                and honors the <code>Idempotency-Key</code> header. Project creation also enforces the plan's{' '}
                <code>projects.max</code> in the backend.
            </p>
        ),
    },
    {
        id: 'workflows-queues',
        title: 'Durable Workflows, Queues & Scheduler',
        body: (
            <p>
                The OnboardUser workflow runs on Laravel's native durable engine: it provisions the initial
                organization, sleeps three days in persisted state, then checks for projects — surviving deploys and
                worker restarts, started exactly once per user at registration. Queue jobs use the native{' '}
                <code>#[job]</code> system; the scheduler dispatches <code>PruneExpiredInvitations</code> daily to
                delete expired, unaccepted invitations.
            </p>
        ),
    },
    {
        id: 'api',
        title: 'Public API',
        body: (
            <>
                <p>
                    Versioned under <code>/api/v1</code> with bearer-token auth: projects (list/create), invitations,
                    member management (role, removal, ownership transfer), billing (subscription status, subscribe,
                    cancel), plus public <code>GET /api/version</code> and <code>GET /api/capabilities</code>. Errors
                    use consistent statuses: 401 guests, 403 forbidden roles, 404 hidden tenants, 422 invalid state or
                    limits.
                </p>
            </>
        ),
    },
    {
        id: 'admin-audit',
        title: 'Admin Console & Audit Trail',
        body: (
            <p>
                <code>/admin</code> and <code>/admin/audit</code> require the explicit global{' '}
                <code>is_platform_admin</code> flag — distinct from organization roles — and answer 404 to everyone
                else. Sensitive actions (logins aside, member changes, invitations, subscription events, project and
                organization lifecycle) append audit entries with actor, tenant, resource and outcome; secrets are never
                logged.
            </p>
        ),
    },
    {
        id: 'cli',
        title: 'saas-kit CLI',
        body: (
            <p>
                <code>saas-kit setup</code> creates <code>.env</code>; <code>saas-kit doctor</code> checks toolchain,
                versions, config, database, Redis and storage with actionable failures;{' '}
                <code>saas-kit make:module &lt;Name&gt;</code> generates a model, handler, SDD spec and test with
                explicit wiring steps. <code>new</code>, <code>make:crud</code>, <code>make:workflow</code>,{' '}
                <code>make:integration</code> and <code>upgrade</code> are specified and report their status honestly
                until implemented.
            </p>
        ),
    },
    {
        id: 'data-upgrade',
        title: 'Data Model & Community → Pro Upgrade',
        body: (
            <p>
                Tables: users, projects (with nullable <code>organization_id</code> from day one), organizations,
                organization_memberships, organization_invitations, subscriptions, usage_records, usage_counters,
                audit_logs, features, plus framework tables (sessions, cache, jobs, workflows). Migrations are
                forward-only: upgrading Community data to Pro creates the initial organization, grants the owner
                membership and backfills projects — idempotently, with no data deleted, covered by automated migration
                tests. Rollback means a new forward migration.
            </p>
        ),
    },
    {
        id: 'testing',
        title: 'Testing',
        body: (
            <p>
                Run <code>cargo test --locked</code> (39 tests), <code>cargo fmt --check</code>,{' '}
                <code>cargo clippy --all-targets -- -D warnings</code>, <code>npm run types:check</code>,{' '}
                <code>npm run check</code> and <code>npm run build</code>. Coverage includes authentication flows,
                project ownership, cross-tenant hiding, RBAC denials, plan limits, subscription transitions, idempotent
                metering, invitation lifecycles, the durable onboarding workflow with time travel, the scheduled prune
                job, and the platform-admin gate.
            </p>
        ),
    },
    {
        id: 'deployment-security',
        title: 'Deployment & Security Model',
        body: (
            <p>
                The Dockerfile is multi-stage: release build, slim runtime, non-root user, healthcheck on{' '}
                <code>/health/live</code>. Compose provides PostgreSQL, Redis, MinIO (S3-compatible) and Mailpit, with
                an optional app service. Security controls: tenant isolation with 404-hiding, backend RBAC, hashed
                tokens (API and invitations), CSRF and session protections from the framework, SSRF-safe webhook design
                (planned), redacted logs, and dependency auditing in CI. Legal templates require legal review; no
                automatic LGPD/GDPR compliance is claimed.
            </p>
        ),
    },
    {
        id: 'editions',
        title: 'Editions, Licensing & Roadmap',
        body: (
            <p>
                Community is free under MIT for original code and useful on its own. Pro (organizations, billing,
                workflows, admin, metering) is a planned commercial edition under a proprietary draft license — not yet
                sold, with experimental price hypotheses shown on the landing page and no charges made anywhere. The
                full capability-by-capability status lives on the{' '}
                <Link href="/features" className="underline">
                    Features page
                </Link>
                ; the public roadmap and known limitations ship in the repository (<code>ROADMAP.md</code>,{' '}
                <code>docs/known-limitations.md</code>).
            </p>
        ),
    },
];

export default function Index() {
    return (
        <div className="mx-auto min-h-screen max-w-5xl px-6 py-10">
            <header className="flex items-center justify-between">
                <div>
                    <h1 className="text-3xl font-semibold tracking-tight">Documentation</h1>
                    <p className="mt-2 text-sm text-zinc-500">
                        Everything the kit does today, how it is built, and what is planned — kept honest by the test
                        suite.
                    </p>
                </div>
                <Link href="/" className="shrink-0 text-sm text-zinc-500 hover:underline">
                    ← Home
                </Link>
            </header>

            <nav aria-label="On this page" className="mt-8 flex flex-wrap gap-2">
                {sections.map((s) => (
                    <a
                        key={s.id}
                        href={`#${s.id}`}
                        className="rounded-full border border-zinc-200 px-3 py-1 text-xs text-zinc-500 dark:border-zinc-800"
                    >
                        {s.title}
                    </a>
                ))}
            </nav>

            {sections.map((s) => (
                <section key={s.id} id={s.id} className="mt-10 scroll-mt-8">
                    <h2 className="text-xl font-semibold tracking-tight">{s.title}</h2>
                    <div className="mt-3 space-y-3 text-sm leading-6 text-zinc-600 dark:text-zinc-400 [&_code]:rounded [&_code]:bg-zinc-100 [&_code]:px-1 [&_code]:text-xs dark:[&_code]:bg-zinc-900">
                        {s.body}
                    </div>
                </section>
            ))}
        </div>
    );
}
