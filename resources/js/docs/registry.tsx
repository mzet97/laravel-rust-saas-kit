import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import CodeBlock from './CodeBlock';

export interface DocTopic {
    slug: string;
    group: string;
    title: string;
    description: string;
    toc: { id: string; label: string }[];
    body: ReactNode;
}

export const topics: DocTopic[] = [
    {
        slug: 'getting-started',
        group: 'Getting Started',
        title: 'Getting Started',
        description: 'Install the kit, start the local stack, and run your first SaaS in minutes.',
        toc: [
            { id: 'prerequisites', label: 'Prerequisites' },
            { id: 'run-locally', label: 'Run it locally' },
            { id: 'demo-routes', label: 'Demo routes' },
        ],
        body: (
            <>
                <h3 id="prerequisites">Prerequisites</h3>
                <p>
                    Rust 1.99+, Node 22/24, and Docker. Nothing else — the Community edition runs fully locally with no
                    commercial credentials.
                </p>
                <h3 id="run-locally">Run it locally</h3>
                <CodeBlock file="terminal">{`docker compose up -d postgres redis minio mailpit
# In a distrobox, prefix Docker with: distrobox-host-exec

cargo run --bin saas-kit -- setup    # creates .env from .env.example
cargo run --bin saas-kit -- doctor   # verifies toolchain, config, DB, Redis, storage
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit   # http://127.0.0.1:8000
npm run build`}</CodeBlock>
                <p>
                    <code>doctor</code> fails with actionable messages when anything is missing — run it first whenever
                    the app misbehaves.
                </p>
                <h3 id="demo-routes">Demo routes</h3>
                <p>
                    <code>/</code> landing, <code>/features</code> capability showcase, <code>/docs</code> this
                    documentation, <code>/register</code> and <code>/login</code> for auth, then <code>/dashboard</code>
                    , <code>/projects</code> and <code>/organizations</code> when signed in. Health checks live at{' '}
                    <code>/health/live</code> and <code>/health/ready</code>; the framework also exposes{' '}
                    <code>/up</code>.
                </p>
            </>
        ),
    },
    {
        slug: 'architecture',
        group: 'Core Concepts',
        title: 'Architecture',
        description: 'A modular monolith on the official Laravel Rust skeleton, with explicit extension boundaries.',
        toc: [
            { id: 'modular-monolith', label: 'Modular monolith' },
            { id: 'boundaries', label: 'Extension boundaries' },
            { id: 'spec-driven', label: 'Spec-driven development' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="modular-monolith">Modular monolith</h3>
                <p>
                    One codebase, one PostgreSQL database, and separate HTTP, queue and scheduler processes started from
                    the same artifact — no microservices, no service mesh. The layout preserves the official skeleton
                    conventions (<code>src/app.rs</code>, <code>src/routes/</code>, <code>src/http/handlers/</code>,{' '}
                    <code>src/models/</code>, <code>database/migrations/</code>) so framework upgrades stay mechanical.
                </p>
                <h3 id="boundaries">Extension boundaries</h3>
                <p>
                    SaaS Core, Community modules, Pro modules, Customer modules, the removable Projects example, and
                    framework adapters are kept apart. Buyers add features through documented extension points — models,
                    handlers, actions, jobs and workflows — without editing the core, so upstream updates keep applying.
                </p>
                <h3 id="spec-driven">Spec-driven development</h3>
                <p>
                    <code>.specify/memory/constitution.md</code> governs the project; specifications under{' '}
                    <code>specs/</code> are detailed just-in-time per milestone, and every requirement traces to code
                    and tests in <code>docs/requirements-traceability.md</code>. A feature is only called done when its
                    tests pass.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/models/project.rs">{`#[model]
pub struct Project {
    pub id: i64,
    pub user_id: i64,
    pub organization_id: Option<i64>,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: String,
    // …
    #[belongs_to]
    pub user: BelongsTo<User>,
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'identity-and-sessions',
        group: 'Core Concepts',
        title: 'Identity & Sessions',
        description: 'Registration, login, logout, session guards and hashed API tokens — all native.',
        toc: [
            { id: 'web-auth', label: 'Web authentication' },
            { id: 'api-tokens', label: 'API tokens' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="web-auth">Web authentication</h3>
                <p>
                    Registration validates a unique, lower-cased e-mail; login redirects back to the page you originally
                    wanted (<code>Redirect::intended</code>); logout invalidates the session and clears Inertia history
                    so the back button cannot resurrect private pages. Passwords are bcrypt-hashed by{' '}
                    <code>create!</code> — plain text never reaches the database.
                </p>
                <h3 id="api-tokens">API tokens</h3>
                <p>
                    API clients authenticate with bearer tokens. Only the SHA-256 hash is stored (
                    <code>users.api_token</code>); the full token is shown once at creation. The stateless request guard
                    lives in <code>src/http/guards.rs</code> and protects every <code>/api/v1</code> route.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/web.rs">{`route.get("/login", auth::show_login);
route.post("/login", auth::login);
route.get("/register", auth::show_register);
route.post("/register", auth::register);
route.post("/logout", auth::logout);
// Signed e-mail verification + anti-enumeration password reset:
route.get("/verify-email/{id}/{hash}", verification::verify);
route.post("/forgot-password", passwords::send_reset_link);`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'tenancy-and-rbac',
        group: 'Core Concepts',
        title: 'Tenancy, Organizations & RBAC',
        description: 'Shared-schema multi-tenancy where membership is the only proof of tenant access.',
        toc: [
            { id: 'tenant-resolution', label: 'Tenant resolution' },
            { id: 'roles', label: 'Roles & permissions' },
            { id: 'members', label: 'Invitations & member management' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="tenant-resolution">Tenant resolution</h3>
                <p>
                    Shared database, shared schema, tenant discriminator. A tenant is resolved only from a proven
                    membership — never from a client-supplied id — and foreign tenants are answered <code>404</code> so
                    existence never leaks. The organization switcher stores the active tenant in the session; dashboard
                    and projects follow it, and the session choice is re-validated against membership on every request.
                </p>
                <h3 id="roles">Roles & permissions</h3>
                <p>
                    Owner, admin, billing, member and viewer. Every mutation checks permissions in the backend (hiding a
                    button is not a control): viewers cannot create projects (<code>403</code>), plain members cannot
                    manage members, and billing actions require <code>billing.manage</code>.
                </p>
                <h3 id="members">Invitations & member management</h3>
                <p>
                    Owners and admins invite by e-mail with hashed, expiring (7 days), single-use tokens; acceptance
                    requires the invited e-mail. Role changes and removals require <code>members.manage</code>.
                    Ownership transfer swaps roles and the owner pointer together, and the last owner can never be
                    demoted or removed — an organization always keeps exactly one valid owner.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/support/tenancy.rs">{`/// The tenant is always resolved from an authenticated user
/// membership — never trusted from a client-supplied id alone.
pub async fn for_user(user: &User, organization_id: i64)
    -> laravel::Result<Option<Self>>
{
    let membership = OrganizationMembership::first_where(
        OrganizationMembership::organization_id.eq(organization_id)
            & OrganizationMembership::user_id.eq(user.id),
    ).await?;
    // No membership -> None -> handlers answer 404, never data.
    // …
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'data-and-upgrade',
        group: 'Core Concepts',
        title: 'Data Model & Upgrade Path',
        description: 'Forward-only migrations and a tested Community → Pro upgrade that never deletes data.',
        toc: [
            { id: 'tables', label: 'Tables' },
            { id: 'upgrade', label: 'Community → Pro upgrade' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="tables">Tables</h3>
                <p>
                    <code>users</code>, <code>projects</code> (with nullable <code>organization_id</code> from day one),{' '}
                    <code>organizations</code>, <code>organization_memberships</code>,{' '}
                    <code>organization_invitations</code>, <code>subscriptions</code>, <code>usage_records</code>,{' '}
                    <code>usage_counters</code>, <code>audit_logs</code>, <code>features</code>, plus framework tables
                    for sessions, cache, jobs and workflows.
                </p>
                <h3 id="upgrade">Community → Pro upgrade</h3>
                <p>
                    Migrations are forward-only in the framework, so upgrading creates the initial organization, grants
                    the owner membership and backfills Community projects into it — idempotently, with no data deleted.
                    Take a backup first; rollback means writing a new forward migration. The path is covered by
                    automated migration tests (<code>tests/tenancy.rs</code>).
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="database/seeders/mod.rs (demo tenant excerpt)">{`let org = create!(Organization {
    name: "Demo Company",
    slug: "demo-company",
    owner_id: demo.id,
}).await?;

create!(OrganizationMembership {
    organization_id: org.id,
    user_id: demo.id,
    role: "owner",
}).await?;`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'billing-and-plans',
        group: 'Commerce',
        title: 'Billing, Plans & Subscriptions',
        description: 'Integer money, a typed plan catalog and an explicit subscription state machine.',
        toc: [
            { id: 'money-plans', label: 'Money & plans' },
            { id: 'state-machine', label: 'Subscription state machine' },
            { id: 'providers', label: 'Payment providers' },
        ],
        body: (
            <>
                <h3 id="money-plans">Money & plans</h3>
                <p>
                    Money is integer minor units with an explicit currency — never floats. The demo catalog (Free,
                    Starter, Professional, Business, Enterprise) defines quantitative limits (<code>users.max</code>,{' '}
                    <code>projects.max</code>, <code>api.requests.monthly</code>) and boolean switches (
                    <code>advanced_analytics.enabled</code>, <code>custom_branding.enabled</code>) in{' '}
                    <code>src/support/billing.rs</code>.
                </p>
                <h3 id="state-machine">Subscription state machine</h3>
                <CodeBlock file="src/support/billing.rs (state machine)">{`trialing -> active -> past_due -> active
   |          |          |
   v          v          v
 expired   canceled <- paused
              |
              +-> active (grace reactivation)`}</CodeBlock>
                <p>
                    Subscriptions persist with provider ids kept for reconciliation. Illegal transitions and unknown
                    plans return <code>422</code>; nothing is silently coerced. Endpoints:{' '}
                    <code>GET /api/v1/billing/subscription</code>, <code>POST /api/v1/billing/subscribe</code>,{' '}
                    <code>POST /api/v1/billing/cancel</code> (all require <code>billing.manage</code>).
                </p>
                <h3 id="providers">Payment providers</h3>
                <p>
                    Payments sit behind a <code>PaymentProvider</code> boundary: Stripe first (hosted checkout — the app
                    never touches card data), Asaas optional for Brazil, and a fake provider for tests and demos that is
                    hard-forbidden when <code>APP_ENV=production</code>. Stripe activates when sandbox credentials are
                    configured; until then billing endpoints run on the fake provider locally.
                </p>
            </>
        ),
    },
    {
        slug: 'entitlements-and-metering',
        group: 'Commerce',
        title: 'Entitlements & Usage Metering',
        description: 'Contracted rights and remaining capacity, enforced in the backend per tenant.',
        toc: [
            { id: 'three-questions', label: 'Three different questions' },
            { id: 'idempotency', label: 'Idempotent consumption' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="three-questions">Three different questions</h3>
                <p>
                    RBAC answers “may this user act?”, entitlements answer “did the organization contract it?”, and
                    metering answers “is capacity left?”. All three are enforced in the backend: project creation checks
                    the effective plan's <code>projects.max</code> (the subscribed plan, or Free when unsubscribed) and
                    answers <code>422</code> at the limit.
                </p>
                <h3 id="idempotency">Idempotent consumption</h3>
                <p>
                    Consumption lands in <code>usage_records</code> with a unique idempotency key and aggregates into{' '}
                    <code>usage_counters</code> per organization, metric and <code>YYYY-MM</code> period. Creating a
                    project through the API meters <code>api.requests.monthly</code> and honors the{' '}
                    <code>Idempotency-Key</code> header, so retried requests never double-count. Counters are strictly
                    per-tenant.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/actions/metering.rs">{`/// Records consumption idempotently and enforces the plan limit.
/// The check, insert and counter update run in one transaction
/// that locks the counter row FOR UPDATE.
pub async fn consume(
    organization_id: i64,
    metric: &str,
    amount: i64,
    idempotency_key: &str,
) -> laravel::Result<bool> { /* … */ }`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'workflows-and-queues',
        group: 'Operations',
        title: 'Workflows, Queues & Scheduler',
        description: 'Native durable workflows and queued jobs — no custom engine, no extra infrastructure.',
        toc: [
            { id: 'onboarding-workflow', label: 'Onboarding workflow' },
            { id: 'jobs-scheduler', label: 'Jobs & scheduler' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="onboarding-workflow">Onboarding workflow</h3>
                <p>
                    <code>OnboardUser</code> runs on Laravel's native durable workflow engine: it provisions the initial
                    organization, sleeps three days in persisted state, then counts projects and flags getting-started
                    tips — surviving deploys and worker restarts. It starts exactly once per user at registration
                    (unique key), and its steps are idempotent so replays are safe.
                </p>
                <h3 id="jobs-scheduler">Jobs & scheduler</h3>
                <p>
                    Queue jobs use the native <code>#[job]</code> system on database or Redis drivers. The scheduler
                    dispatches <code>PruneExpiredInvitations</code> daily to delete expired, never-accepted invitations.
                    Run the scheduler with <code>schedule:run</code> on a one-minute cron and workers with{' '}
                    <code>queue:work</code> in production.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/workflows/onboard_user.rs">{`#[workflow]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("provision initial organization", …).await?;
        run.sleep(3.days()).await?;
        let projects = run.step("count projects", …).await?;
        if projects == 0 {
            run.step("flag getting-started tips", …).await?;
        }
        Ok(())
    }
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'notifications',
        group: 'Operations',
        title: 'Notifications',
        description: 'Queued e-mail delivery with retries and a per-user in-app notification center.',
        toc: [
            { id: 'email-jobs', label: 'E-mail jobs' },
            { id: 'in-app', label: 'In-app center' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="email-jobs">E-mail jobs</h3>
                <p>
                    Invitations are delivered by the <code>SendInvitationEmail</code> queue job (3 tries, backoff,
                    30-second timeout); permanently failed jobs land in <code>failed_jobs</code> for platform-admin
                    inspection at <code>GET /api/v1/admin/failed-jobs</code> (payloads are never exposed there, they can
                    carry secrets). The plain invitation token travels only in the transient queue payload and the
                    one-time API response — at rest it is a SHA-256 hash.
                </p>
                <h3 id="in-app">In-app center</h3>
                <p>
                    <code>GET /api/v1/notifications</code> lists the caller's latest notifications with an unread count,
                    and <code>POST /api/v1/notifications/{'{id}'}/read</code> marks one read. Everything is scoped per
                    user: another user's notification answers 404. The first producer notifies the organization owner
                    when an invitation is accepted. Channel preferences and dedupe controls are the next slice.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/jobs/send_invitation_email.rs">{`#[derive(Queueable)]
pub struct SendInvitationEmail { /* email, org, role, url, locale */ }

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()],
      timeout = 30.seconds())]
impl SendInvitationEmail {
    pub async fn handle(self) -> laravel::Result<()> {
        laravel::mail::to(&self.email)
            .send(MemberInvited { /* … */ }).await?;
        Ok(())
    }
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'files-and-storage',
        group: 'Operations',
        title: 'Files & Storage',
        description: 'Private, tenant-namespaced files with signed downloads and per-plan byte limits.',
        toc: [
            { id: 'uploads', label: 'Uploads & limits' },
            { id: 'downloads', label: 'Signed downloads' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="uploads">Uploads & limits</h3>
                <p>
                    <code>POST /api/v1/files</code> accepts base64 JSON uploads, rejects traversal names (<code>/</code>
                    , <code>\\</code>, <code>..</code>) and enforces the plan's <code>storage.max_bytes</code> in the
                    backend. Storage keys are generated on the server as{' '}
                    <code>
                        tenants/{'{org}'}/{'{random}'}/{'{name}'}
                    </code>{' '}
                    — the key is never an authorization mechanism; every read checks tenant and role first. A daily job
                    prunes file records whose blobs are gone.
                </p>
                <h3 id="downloads">Signed downloads</h3>
                <p>
                    Files are private by default. <code>GET /api/v1/files/{'{id}'}/download</code> returns a signed URL
                    valid for 5 minutes, only for members of the owning tenant; everyone else gets 404. Local
                    development uses the framework's local disk; S3-compatible storage (MinIO in Compose) is
                    configuration, not code.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/http/handlers/files.rs">{`fn tenant_file(file: &StoredFile, tenant: &TenantContext)
    -> laravel::Result<()>
{
    if file.organization_id != tenant.organization.id {
        laravel::abort!(404); // foreign files are invisible
    }
    Ok(())
}
// Uploads land under "tenants/{org_id}/…" with the plan's
// byte limit enforced; downloads are 5-minute signed URLs.`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'admin-and-audit',
        group: 'Operations',
        title: 'Admin Console & Audit Trail',
        description: 'A global platform surface, strictly separated from organization roles.',
        toc: [
            { id: 'platform-admin', label: 'Platform admin' },
            { id: 'audit', label: 'Audit trail' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="platform-admin">Platform admin</h3>
                <p>
                    <code>/admin</code> and <code>/admin/audit</code> require the explicit global{' '}
                    <code>is_platform_admin</code> flag — distinct from organization owners and admins — and answer{' '}
                    <code>404</code> to everyone else, so the surface is not disclosed. The overview shows real counts
                    (organizations, users, active subscriptions); no financial metric is ever fabricated.
                </p>
                <h3 id="audit">Audit trail</h3>
                <p>
                    Sensitive actions append entries with actor, tenant, resource and outcome: invitations, role
                    changes, removals, ownership transfers, subscription events and project lifecycle. Secrets,
                    passwords and tokens are never logged.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/http/handlers/admin.rs">{`fn require_platform_admin(user: &User) -> laravel::Result<()> {
    if !user.is_platform_admin {
        laravel::abort!(404); // surface is not disclosed
    }
    Ok(())
}`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'deployment-and-security',
        group: 'Operations',
        title: 'Deployment & Security',
        description: 'Multi-stage Docker image, local Compose stack and the security model behind the kit.',
        toc: [
            { id: 'docker', label: 'Docker & Compose' },
            { id: 'security-model', label: 'Security model' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="docker">Docker & Compose</h3>
                <p>
                    The Dockerfile is multi-stage: release build, slim runtime, non-root user, healthcheck on{' '}
                    <code>/health/live</code>. Compose provides PostgreSQL, Redis, MinIO (S3-compatible) and Mailpit,
                    plus an optional <code>app</code> profile. Configure everything through environment variables;
                    secrets never enter the image.
                </p>
                <h3 id="security-model">Security model</h3>
                <p>
                    Tenant isolation with 404-hiding, backend RBAC on every mutation, hashed tokens (API and
                    invitations), CSRF and session protections from the framework, redacted logs and dependency auditing
                    in CI. The STRIDE threat model lives in <code>docs/security/threat-model.md</code>. Legal templates
                    require legal review; no automatic LGPD/GDPR compliance is claimed.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="compose.yaml">{`services:
  postgres:  # PostgreSQL 17
  redis:     # queues, cache, sessions
  minio:     # S3-compatible file storage
  mailpit:   # local e-mail capture
# In this distrobox environment, prefix Docker commands with
# distrobox-host-exec; on a normal host plain docker works.`}</CodeBlock>
            </>
        ),
    },
    {
        slug: 'public-api',
        group: 'Reference',
        title: 'Public API',
        description: 'Versioned REST API with bearer-token authentication and consistent error semantics.',
        toc: [
            { id: 'authentication', label: 'Authentication' },
            { id: 'endpoints', label: 'Endpoints' },
            { id: 'errors', label: 'Errors' },
        ],
        body: (
            <>
                <h3 id="authentication">Authentication</h3>
                <p>
                    Send <code>Authorization: Bearer &lt;token&gt;</code>. Tokens are stored only as SHA-256 hashes.
                    Public, unauthenticated endpoints: <code>GET /api/version</code> and{' '}
                    <code>GET /api/capabilities</code> (the same catalog that powers{' '}
                    <Link href="/features">the Features page</Link>).
                </p>
                <h3 id="endpoints">Endpoints</h3>
                <CodeBlock file="src/routes/api.rs">{`GET    /api/v1/projects
POST   /api/v1/projects                         (Idempotency-Key supported)
POST   /api/v1/organizations/{org}/invitations
PATCH  /api/v1/organizations/{org}/members/{membership}/role
DELETE /api/v1/organizations/{org}/members/{membership}
POST   /api/v1/organizations/{org}/transfer-ownership
POST   /api/v1/organizations/{org}/deletion     (owner, 7-day grace workflow)
POST   /api/v1/organizations/{org}/export       (data-export workflow)
GET    /api/v1/files          POST /api/v1/files
GET    /api/v1/files/{id}/download              (signed, 5 minutes)
GET    /api/v1/search?q=...                     (tenant-filtered)
GET    /api/v1/notifications  POST /api/v1/notifications/{id}/read
GET    /api/v1/api-keys       POST /api/v1/api-keys   DELETE /api/v1/api-keys/{id}
GET    /api/v1/webhooks       POST /api/v1/webhooks   (signed deliveries)
POST   /api/v1/ai/chat                          (metered, optional gateway)
GET    /api/v1/billing/subscription
POST   /api/v1/billing/subscribe  POST /api/v1/billing/cancel
POST   /api/v1/billing/asaas/pix                (optional, Brazil)`}</CodeBlock>
                <h3 id="errors">Errors</h3>
                <p>
                    <code>401</code> guests, <code>403</code> forbidden roles, <code>404</code> hidden tenants and
                    unknown resources, <code>422</code> invalid input, illegal state transitions and exhausted plan
                    limits.
                </p>
            </>
        ),
    },
    {
        slug: 'saas-kit-cli',
        group: 'Reference',
        title: 'saas-kit CLI',
        description: 'Project tooling for setup, diagnosis and architecture-consistent code generation.',
        toc: [
            { id: 'commands', label: 'Commands' },
            { id: 'generators', label: 'Generators' },
        ],
        body: (
            <>
                <h3 id="commands">Commands</h3>
                <CodeBlock file="terminal">{`cargo run --bin saas-kit -- setup          # create .env from .env.example
cargo run --bin saas-kit -- doctor         # toolchain, config, DB, Redis, storage
cargo run --bin saas-kit -- make:module <Name>`}</CodeBlock>
                <p>
                    <code>doctor</code> exits non-zero with an actionable fix per failure. <code>new</code>,{' '}
                    <code>make:crud</code>, <code>make:workflow</code>, <code>make:integration</code> and{' '}
                    <code>upgrade</code> are specified requirements that report their status honestly until implemented.
                </p>
                <h3 id="generators">Generators</h3>
                <p>
                    <code>make:module</code> generates a model with factory, a resource handler, an SDD specification
                    and a test, then prints the explicit wiring steps (module registration, routes, migration) so the
                    build never breaks silently.
                </p>
            </>
        ),
    },
    {
        slug: 'testing',
        group: 'Reference',
        title: 'Testing',
        description: 'Full-stack HTTP tests with factories, fakes and time travel — 82 tests plus Playwright E2E.',
        toc: [
            { id: 'run', label: 'Running the suite' },
            { id: 'coverage', label: 'What is covered' },
        ],
        body: (
            <>
                <h3 id="run">Running the suite</h3>
                <CodeBlock file="terminal">{`cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
npm run types:check && npm run check && npm run build`}</CodeBlock>
                <p>
                    Documentation is gated at 100%: <code>scripts/check-docs.sh</code> fails CI unless every public Rust
                    item carries rustdoc in both editions and every source file is documented. Generate the API
                    reference locally with <code>cargo doc --open</code>.
                </p>
                <p>
                    Tests need the local PostgreSQL and Redis from Compose; the suite refreshes the database per test.
                </p>
                <h3 id="coverage">What is covered</h3>
                <p>
                    Authentication flows (register, login, wrong password, guest redirects), project ownership,
                    cross-tenant hiding in lists and member routes, RBAC denials, plan limits, subscription transitions,
                    idempotent per-tenant metering, invitation lifecycle (accept, reuse, wrong e-mail), member
                    management with the last-owner invariant, session organization switching, the durable onboarding
                    workflow with time travel, the scheduled prune job, feature-flag and capability contracts, and the
                    platform-admin gate.
                </p>
            </>
        ),
    },
    {
        slug: 'getting-the-kit',
        group: 'Commerce',
        title: 'Getting the Kit (Purchase & Activation)',
        description: 'Buy through Gumroad, download, verify, and run the kit for the first time.',
        toc: [
            { id: 'purchase', label: 'Purchase on Gumroad' },
            { id: 'verify', label: 'Verify your download' },
            { id: 'first-run', label: 'First run' },
            { id: 'updates', label: 'Updates & support' },
        ],
        body: (
            <>
                <h3 id="purchase">Purchase on Gumroad</h3>
                <p>
                    Commercial distribution runs through Gumroad, which acts as merchant of record (global sales tax and
                    VAT are handled there). The kit itself is fair-code: the purchase buys the packaged release, updates
                    window and support — the license and its donation clause live in <code>LICENSE</code> and apply
                    identically to every copy, including the free one.
                </p>
                <h3 id="verify">Verify your download</h3>
                <CodeBlock file="terminal">{`sha256sum -c SHA256SUMS   # every package ships checksums
tar -xzf laravel-rust-saas-kit-*.tar.gz`}</CodeBlock>
                <h3 id="first-run">First run</h3>
                <CodeBlock file="terminal">{`cargo run --bin saas-kit -- setup   # .env from .env.example
cargo run --bin saas-kit -- doctor  # toolchain, DB, Redis, storage checks
docker compose up -d postgres redis minio mailpit
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit  # http://127.0.0.1:8000`}</CodeBlock>
                <p>
                    Sign in with the seeded demo account (<code>demo@example.com</code>) after running the database
                    seeder, or register your own user — the dashboard tour walks every module against real data.
                </p>
                <h3 id="updates">Updates &amp; support</h3>
                <p>
                    Releases are versioned with upgrade guides; customer modules live outside the core so updates do not
                    rewrite your code. There is no license server and no phone-home: activation is simply downloading
                    with your Gumroad receipt email.
                </p>
            </>
        ),
    },
    {
        slug: 'rust-api-reference',
        group: 'Reference',
        title: 'Rust API Reference (100% of the Code)',
        description: 'Every public Rust item in the kit is documented — browse the generated reference.',
        toc: [
            { id: 'open', label: 'Open the reference' },
            { id: 'module-map', label: 'Module map' },
            { id: 'gate', label: 'The 100% gate' },
        ],
        body: (
            <>
                <h3 id="open">Open the reference</h3>
                <p>
                    The complete Rust API reference is generated from the source with <code>cargo doc</code> and served
                    by this site: <a href="/rustdoc/app/index.html">open the Rust API reference</a>. Every module,
                    struct, field and function in the kit is there, with the same doc comments shipped in the source.
                </p>
                <CodeBlock file="terminal">{`sh scripts/build-rustdoc.sh   # regenerates public/rustdoc/
# or browse locally:
cargo doc --open`}</CodeBlock>
                <h3 id="module-map">Module map</h3>
                <p>
                    Where everything lives: <code>src/actions</code> business actions (tenancy, billing, metering,
                    audit, notifications, webhooks); <code>src/http/handlers</code> web/API handlers;{' '}
                    <code>src/workflows</code> durable workflows; <code>src/jobs</code> queued jobs;{' '}
                    <code>src/models</code> typed models; <code>src/support</code> billing/tenancy/providers/catalog;{' '}
                    <code>src/routes</code> route registration; <code>database/migrations</code> forward-only schema;{' '}
                    <code>database/seeders</code> demo data. Each file opens with its own module documentation in the
                    reference.
                </p>
                <h3 id="gate">The 100% gate</h3>
                <p>
                    Coverage is enforced, not aspirational: <code>scripts/check-docs.sh</code> runs in CI and fails
                    unless <code>missing_docs</code> is clean in both editions and every source file carries
                    documentation. If it is not documented, the build is red.
                </p>
            </>
        ),
    },
    {
        slug: 'editions-and-roadmap',
        group: 'Reference',
        title: 'Editions, Licensing & Roadmap',
        description: 'What each edition includes, how licensing works, and what comes next.',
        toc: [
            { id: 'editions', label: 'Editions' },
            { id: 'roadmap', label: 'Roadmap' },
            { id: 'example', label: 'Example' },
        ],
        body: (
            <>
                <h3 id="editions">Editions</h3>
                <p>
                    The whole kit is open source under one license with a revenue donation clause: free to use, modify
                    and build commercial products with; in any month where revenue from apps built with the kit exceeds
                    US$10,000, you donate 1% of that month's gross revenue to the project. The Community build (minimal
                    composition) and the full build share the same license — no paid edition, no DRM, no license server.
                    Strictly this is a fair-code/source-available model, not OSI-approved open source, and the license
                    is a draft pending legal review. Compare every capability on the{' '}
                    <Link href="/features">Features page</Link>.
                </p>
                <h3 id="roadmap">Roadmap</h3>
                <p>
                    All 31 catalogued capabilities are implemented and test-proven, including live Stripe sandbox
                    checkout and webhooks. Next: public Early Access publication (owner-gated), Asaas incoming webhooks
                    with production keys, and revenue analytics once real payment data exists. Known limitations are
                    published in <code>docs/known-limitations.md</code> and the public roadmap in{' '}
                    <code>ROADMAP.md</code>.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="LICENSE">{`Free below US$10,000/month of attributable revenue.
Above it: donate 1% of that month's gross revenue,
due within 30 days. No DRM, no license server,
no phone-home. (Draft — legal review pending.)`}</CodeBlock>
            </>
        ),
    },
];
