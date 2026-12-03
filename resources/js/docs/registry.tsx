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
        description: 'How to use these docs, then run the kit in minutes.',
        toc: [
            { id: 'how-to-use', label: 'How to use these docs' },
            { id: 'prerequisites', label: 'Prerequisites' },
            { id: 'run-locally', label: 'Run it locally' },
            { id: 'demo-routes', label: 'Demo routes' },
        ],
        body: (
            <>
                <h3 id="how-to-use">How to use these docs</h3>
                <p>These docs are organized into three sections, like the Next.js documentation:</p>
                <p>
                    <strong>Getting Started</strong> — a step-by-step tutorial that builds a working SaaS: first app,
                    team and billing, then integrations and shipping. Start here if this is your first hour with the
                    kit.
                </p>
                <p>
                    <strong>Guides</strong> — task-focused walkthroughs for one use case each (auth, tenancy, billing,
                    workflows, files, AI). Choose what is relevant to you.
                </p>
                <p>
                    <strong>Reference</strong> — Core Concepts, Commerce, Operations and the Rust API Reference:
                    detailed, factual documentation for every feature, with code copied from this repository.
                </p>
                <h3 id="prerequisites">Prerequisites</h3>
                <p>
                    Rust 1.99+, Node 22/24, and Docker. This documentation assumes you are comfortable with Rust basics
                    and web development; no PHP or Laravel experience is assumed.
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
                    <strong>Good to know:</strong> <code>doctor</code> fails with actionable messages when anything is
                    missing — run it first whenever the app misbehaves. Continue to{' '}
                    <Link href="/docs/tutorial-first-app">Tutorial: Your First App</Link> when the landing page loads.
                </p>
                <h3 id="demo-routes">Demo routes</h3>
                <p>
                    <code>/</code> landing, <code>/features</code> capability showcase, <code>/docs</code> this
                    documentation, <code>/register</code> and <code>/login</code> for auth, then the real app at{' '}
                    <code>/dashboard</code>. Health checks live at <code>/health/live</code> and{' '}
                    <code>/health/ready</code>.
                </p>
            </>
        ),
    },

    {
        slug: 'tutorial-first-app',
        group: 'Getting Started',
        title: 'Tutorial: Your First App',
        description: 'Register, watch onboarding run, create a project, and search with Ctrl+K.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'step-1', label: '1. Create your account' },
            { id: 'step-2', label: '2. Meet your organization' },
            { id: 'step-3', label: '3. Create a project' },
            { id: 'step-4', label: '4. Search everything' },
            { id: 'what-you-built', label: 'What you built' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    This tutorial assumes you finished <Link href="/docs/getting-started">Getting Started</Link> and the
                    app is running at <code>http://127.0.0.1:8000</code> with PostgreSQL, Redis, MinIO and Mailpit up.
                    You will use the kit exactly the way your own customers will: sign up in the browser, let the
                    platform provision your tenant in the background, and create real, persisted data. Nothing in this
                    tutorial is mocked — every screen you touch writes to the same database your production users would
                    write to, and every background process you will watch is the real queue worker and workflow engine
                    of the framework.
                </p>
                <p>
                    By the end you will have: a verified account, an organization you own, a persisted project, and a
                    working mental model of how tenants, workflows and search fit together. That model is the foundation
                    for the next two tutorials, where you add a team, turn on billing, and integrate with the API.
                </p>
                <h3 id="step-1">1. Create your account</h3>
                <p>
                    Open <code>/register</code> and create an account with a real-looking e-mail address — for example{' '}
                    <code>you@example.com</code>. The form validates the name, the e-mail format and a confirmed
                    password, hashes the password, and creates the user row. Two things then happen that are worth
                    noticing, because they show how this kit is put together.
                </p>
                <p>
                    First, you receive a signed, expiring verification link. In development it lands in Mailpit at{' '}
                    <code>http://127.0.0.1:8025</code>, so open that inbox, find the message, and click the link. The
                    link is signed by the framework; tampering with the user id or the hash in the URL makes it fail,
                    which is exactly the property you want before you trust an e-mail address with password resets and
                    invitations later.
                </p>
                <p>
                    Second — and this is the important one — registration starts the durable <code>OnboardUser</code>{' '}
                    workflow exactly once for your user. Click <code>Workflows</code> in the sidebar now and find the
                    run: it is persisted in the framework's own <code>workflow_runs</code> table, the same table the
                    queue worker reads. The run provisions your initial organization, then sleeps for three days in
                    durable state, then wakes up and counts your projects. Kill the worker, restart the server, come
                    back tomorrow: the run is still there, in the same state. That is the difference between a durable
                    workflow and a delayed job, and it is why onboarding, trial lifecycle, data export and organization
                    deletion are all built on this engine in the kit.
                </p>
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
                <p>
                    <strong>Good to know:</strong> the workflow starts exactly once per user because it is dispatched
                    with a unique key. Replays — a retried job, a double-submitted form, a redelivered event — do not
                    create a second organization. Whenever you write side effects into a step, keep them idempotent the
                    way <code>ensure_initial_organization</code> is: check-then-create, safe to run twice.
                </p>
                <h3 id="step-2">2. Meet your organization</h3>
                <p>
                    Log in and look at the dashboard. The guided tour at the top — "Try the whole kit in 5 minutes" — is
                    computed from your live tenant data, not from a script: it checks whether your organization has a
                    project, a second member, a file, an API key, a webhook endpoint and a subscription, and ticks each
                    one off as you complete it during these tutorials. Under it, your projects list is empty for now.
                </p>
                <p>
                    The organization the workflow provisioned is your tenant. Everything you create from here on —
                    projects, files, subscriptions, usage — is stamped with its id, and every query the app makes is
                    scoped by it. You never pass a tenant id from the browser and have it trusted: the tenant is
                    resolved from your authenticated membership on every request. If you later join a second
                    organization, you switch tenants explicitly under <code>Organizations</code>, and the session
                    remembers which tenant is active.
                </p>
                <h3 id="step-3">3. Create a project</h3>
                <p>
                    Follow the first tour step to <code>Projects</code> and create a project called{' '}
                    <code>Website relaunch</code>. The create form is validated by a typed input struct; an empty name
                    comes back as a structured 422 error, rendered next to the field, instead of a generic failure page.
                    Create a second one called <code>Mobile app</code> so search has something interesting to find. Both
                    rows are real: refresh the page, restart the server, log out and back in — they persist, because
                    they were written through the typed model layer into PostgreSQL, inside your tenant scope.
                </p>
                <p>
                    Notice the status pill next to each project. Projects are the kit's removable example module: they
                    demonstrate the pattern — typed model, tenant-scoped handler, validated input, broadcast event —
                    that you will copy for your own domain objects with <code>saas-kit make:module</code>. Deleting the
                    module removes the example without touching the SaaS core.
                </p>
                <h3 id="step-4">4. Search everything</h3>
                <p>
                    Press <code>Ctrl+K</code> (or <code>Cmd+K</code> on macOS) anywhere in the app and type{' '}
                    <code>web</code>. The command palette queries the session-authenticated search endpoint, which
                    searches projects, files and organizations — but only inside tenants you belong to, and only the
                    record types your role may read. A viewer in another organization searching the same word gets an
                    empty result set, not your project with the name redacted: the filters live in the queries
                    themselves, so results, snippets and counts can never leak across tenants.
                </p>
                <p>
                    Try the negative case too, because it is the one your security review will ask about: search for a
                    word that only exists in a tenant you do not belong to. The answer is "No results in your
                    organizations", indistinguishable from a word that exists nowhere. That indistinguishability is
                    deliberate — the same 404-over-403 principle hides foreign projects, files and organizations
                    throughout the kit.
                </p>
                <h3 id="what-you-built">What you built</h3>
                <p>
                    You now have a verified user, a provisioned tenant, two persisted projects and a search surface —
                    and, more importantly, you have seen the three ideas the whole kit is organized around: tenants are
                    proven by membership, long-running work is durable and observable, and isolation is enforced in
                    queries rather than in presentation. Every module you meet next is a variation on those themes.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue to <Link href="/docs/tutorial-team-and-billing">Tutorial: Team &amp; Billing</Link> to
                    invite a teammate with a role, activate a subscription through Stripe's hosted checkout in test
                    mode, and read the usage metering that those actions produce.
                </p>
            </>
        ),
    },
    {
        slug: 'tutorial-team-and-billing',
        group: 'Getting Started',
        title: 'Tutorial: Team & Billing',
        description: 'Invite a member, assign roles, subscribe with Stripe sandbox, and read usage.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'step-1', label: '1. Invite a teammate' },
            { id: 'step-2', label: '2. Subscribe (Stripe sandbox)' },
            { id: 'step-3', label: '3. Read usage' },
            { id: 'what-you-built', label: 'What you built' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    This tutorial continues from <Link href="/docs/tutorial-first-app">Your First App</Link>: you have
                    an account, an organization and two projects. Now you will do the two things that turn a single-user
                    app into a SaaS — add a team with roles, and charge for it. Both are worth doing slowly the first
                    time, because the details (single-use invitations, webhook-driven activation, idempotent metering)
                    are exactly the places where hand-rolled implementations quietly go wrong in production.
                </p>
                <h3 id="step-1">1. Invite a teammate</h3>
                <p>
                    Open <code>Organizations</code> and invite a second e-mail address — a plus-address of your own,
                    such as <code>you+teammate@example.com</code>, works well because Mailpit will catch the message.
                    Pick the <code>member</code> role for now. When you send the invitation, three protections apply
                    that you should know about before you build on this flow: only the invitation's SHA-256 hash is
                    stored, so a leaked database does not leak usable invite links; the invitation expires; and it can
                    be accepted exactly once, after which the same link is dead.
                </p>
                <p>
                    The e-mail itself is sent by the queued <code>SendInvitationEmail</code> job with retries and
                    backoff. If the mail server is down, the job retries instead of failing your request, and if it
                    ultimately fails it lands in <code>failed_jobs</code> where the platform admin can inspect it. Open
                    the invitation in Mailpit, accept it in a private browser window (so you are not logged in as
                    yourself), and set a password. You are now two users in one tenant.
                </p>
                <CodeBlock file="src/jobs/send_invitation_email.rs">{`#[job(tries = 3, backoff = [10.seconds(), 1.minutes()],
      timeout = 30.seconds())]
impl SendInvitationEmail {
    pub async fn handle(self) -> laravel::Result<()> {
        laravel::mail::to(&self.email)
            .send(MemberInvited { /* … */ }).await?;
        Ok(())
    }
}`}</CodeBlock>
                <p>
                    Now experiment with roles, because the role matrix is enforced in the backend and the UI will not
                    warn you about all of it. As the owner, change your teammate to <code>viewer</code>, then, in their
                    window, try to create a project: the mutation is refused server-side. Change them to{' '}
                    <code>billing</code> and notice what they can and cannot see — the billing role exists so a finance
                    colleague can manage the subscription without becoming an admin. Finally, read the ownership rules
                    before you ever need them: only an owner can transfer ownership, the transfer keeps a valid owner at
                    all times, and an organization can never be left ownerless. These are invariants in code, tested
                    automatically, not conventions in a README.
                </p>
                <p>
                    <strong>Good to know:</strong> every one of these actions — invitation sent, role changed, member
                    removed, ownership transferred — is written to the append-only audit trail. As platform admin you
                    can read it under <code>Platform Admin → Audit Logs</code>; as an owner you will meet the same trail
                    again when something needs explaining to a customer.
                </p>
                <h3 id="step-2">2. Subscribe (Stripe sandbox)</h3>
                <p>
                    Open <code>Billing &amp; Usage</code>. Before any money moves, understand the shape of the flow,
                    because it is the opposite of what most demos do: the browser never activates anything. You choose a
                    plan, the app creates a hosted checkout session with the provider, you pay on the provider's page,
                    and the subscription in this app changes state only when a signed webhook arrives and is verified,
                    deduplicated and applied to the state machine. If the webhook never comes, the subscription never
                    activates — that is a feature, because webhooks can be replayed and verified, while browser
                    redirects can be faked by anyone.
                </p>
                <p>
                    With the test keys from your <code>.env</code> in place, start the Starter plan and complete the
                    hosted checkout with the test card <code>4242 4242 4242 4242</code>, any future expiry and any CVC.
                    While you do that, have the webhook forwarding running so Stripe can reach your machine:
                </p>
                <CodeBlock file="terminal">{`stripe listen --forward-to localhost:8000/api/webhooks/stripe
# then pay in the hosted checkout with 4242 4242 4242 4242`}</CodeBlock>
                <p>
                    Back in the app, the subscription shows <code>active</code>. What happened under the hood: the
                    checkout completion created the subscription record, and the <code>invoice.paid</code> event moved
                    it to active through the state machine below. Provider event ids are stored, so if Stripe retries
                    the same event — it will, at least once, in real life — the second delivery is acknowledged and
                    ignored instead of double-applying. Cancel from the same page and watch the state move again;
                    reactivate and it returns. Money is handled as integer minor units everywhere, so there are no
                    floating-point surprises in proration or totals.
                </p>
                <CodeBlock file="src/support/billing.rs (state machine)">{`trialing -> active -> past_due -> active
     |          |           |
     +----------+-----------+-> canceled`}</CodeBlock>
                <p>
                    <strong>Good to know:</strong> if the app is configured with the fake payment provider, everything
                    appears to work locally with no network at all — which is precisely why the fake provider is refused
                    at boot when the environment is production. A misconfigured production deploy fails loudly at
                    startup instead of silently recording subscriptions that were never paid.
                </p>
                <h3 id="step-3">3. Read usage</h3>
                <p>
                    Stay on <code>Billing &amp; Usage</code> and read the usage panel. Usage is metered per tenant, per
                    metric, per period — API requests and AI tokens are the built-in metrics — and it is recorded
                    through a single idempotent entry point: every consumption carries an idempotency key, and the
                    check, the limit test, the record insert and the counter increment run in one transaction that locks
                    the counter row. Two concurrent requests cannot jointly sneak past a plan limit, and a rejected
                    consumption writes nothing at all.
                </p>
                <p>
                    To see it move, use the AI Playground for a chat (the next tutorial configures it) or make a few API
                    calls with an API key, then reload the billing page. The number you see is an aggregate counter,
                    backed by individual usage records you can audit. When usage approaches a plan limit, the same check
                    that records consumption is the one that refuses it — there is no second, forgettable code path for
                    enforcement.
                </p>
                <h3 id="what-you-built">What you built</h3>
                <p>
                    Your tenant now has two members with different roles, an active subscription whose state you can
                    trace to specific provider events, and metering you can trust under retries and concurrency. You
                    also have the audit entries to prove all of it happened. This is the commercial core of the kit;
                    everything else is reach.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Continue to <Link href="/docs/tutorial-integrate-and-ship">Tutorial: Integrate &amp; Ship</Link> for
                    API keys, outgoing webhooks and files — or go deeper on this page's topics with{' '}
                    <Link href="/docs/guide-billing">Guide: Billing with Stripe &amp; Asaas</Link> and{' '}
                    <Link href="/docs/guide-tenancy-rbac">Guide: Multi-Tenancy &amp; RBAC</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'tutorial-integrate-and-ship',
        group: 'Getting Started',
        title: 'Tutorial: Integrate & Ship',
        description: 'API keys, outgoing webhooks, private files, and the production checklist.',
        toc: [
            { id: 'before-you-begin', label: 'Before you begin' },
            { id: 'step-1', label: '1. Create an API key' },
            { id: 'step-2', label: '2. Register a webhook' },
            { id: 'step-3', label: '3. Upload a file' },
            { id: 'step-4', label: '4. Ship checklist' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="before-you-begin">Before you begin</h3>
                <p>
                    This final tutorial connects your tenant to the outside world — machines calling your API, your app
                    calling other systems, and files moving in and out — and then walks the checklist that separates
                    this local demo from a production deployment. It assumes you completed{' '}
                    <Link href="/docs/tutorial-team-and-billing">Team &amp; Billing</Link>, so your organization has a
                    second member and an active subscription.
                </p>
                <h3 id="step-1">1. Create an API key</h3>
                <p>
                    Open <code>Settings → API Keys</code> and create a key named <code>ci</code>. The full token is
                    displayed exactly once, on this screen, and never again — the database stores only its SHA-256 hash,
                    so neither you nor an attacker with a database dump can recover it later. Copy it now, then call the
                    versioned API the way an integration would:
                </p>
                <CodeBlock file="terminal">{`curl http://127.0.0.1:8000/api/v1/projects \
  -H "Authorization: Bearer <your-key>"

curl -X POST http://127.0.0.1:8000/api/v1/projects \
  -H "Authorization: Bearer <your-key>" \
  -H "Content-Type: application/json" \
  -d '{"name": "Created by API"}'`}</CodeBlock>
                <p>
                    The project you create appears immediately in the web UI, because it is the same tenant, the same
                    model and the same authorization rules — the API is not a separate application bolted on the side.
                    Keys can be scoped, can expire, and can be revoked; revoking this one and repeating the call is a
                    worthwhile thirty seconds, because you will see the 401 your integrators will see. Your teammate's
                    key, if they create one, lists only what their role allows: the token guard authenticates the key,
                    then the same RBAC you met in the UI decides what it may do.
                </p>
                <p>
                    <strong>Good to know:</strong> treat a leaked key like a leaked password — revoke first, investigate
                    second. Because only hashes are stored, rotation is cheap: issue a new key, switch the integration,
                    revoke the old one. The audit trail records issuance and revocation with the actor and timestamp.
                </p>
                <h3 id="step-2">2. Register a webhook</h3>
                <p>
                    Open <code>Settings → Webhooks</code> and register an endpoint you control — a request-bin style URL
                    is perfect for this tutorial. When domain events fire in your tenant (a project is created, a member
                    joins), the app delivers a signed JSON payload: the signature is an HMAC over the timestamp and the
                    raw body, so your receiver can verify that the delivery genuinely came from this app and was not
                    replayed from an old capture. Deliveries are retried with backoff and every attempt is recorded, so
                    the deliveries list under the endpoint is your first debugging stop when an integration partner says
                    "we never received it".
                </p>
                <p>
                    Create a project now and watch the delivery arrive. Then look at the recorded attempt: status code,
                    timing, and the payload that was sent. Two protections deserve your attention before you point
                    webhooks at real systems. First, endpoint URLs are validated against server-side request forgery —
                    addresses that resolve to private or metadata ranges are refused, and the check considers where the
                    name resolves, not just how it looks. Second, the signing secret belongs to the endpoint: rotate it
                    by replacing the endpoint, and have receivers accept the current secret before you cut over.
                </p>
                <h3 id="step-3">3. Upload a file</h3>
                <p>
                    Open <code>Files</code> and upload something — a PDF, an image, a text file. The upload is checked
                    against your plan's byte limit before it is stored, and the object lands in storage under your
                    tenant's namespace (<code>tenants/&lt;organization&gt;/…</code>), never in a shared flat bucket
                    where a guessed key could reach another customer's data. Download it again: the link you receive is
                    a signed URL that expires in five minutes, which is the right default for anything you would not
                    want forwarded around indefinitely.
                </p>
                <p>
                    Locally, storage is MinIO through the S3-compatible disk; in production the same code talks to real
                    S3 by configuration alone. Files whose database rows disappear — a tenant deleted, an upload
                    abandoned mid-flight — are pruned by the orphan-cleanup job, so storage does not silently grow
                    forever. As with webhooks, the negative case matters: a file id from another tenant answers 404,
                    exactly as if it had never existed.
                </p>
                <h3 id="step-4">4. Ship checklist</h3>
                <p>
                    You have now exercised every commercial module of the kit as a user. Turning this into a production
                    service is a short, explicit checklist rather than a research project. Run{' '}
                    <code>saas-kit doctor</code> on the target machine and fix everything it flags. Replace every test
                    credential with production credentials, and confirm the app refuses to boot with the fake payment
                    provider in the production environment. Run the queue worker and the scheduler under a supervisor so
                    workflows and jobs survive restarts, and put the readiness endpoint (<code>/api/health/ready</code>)
                    behind your load balancer — it degrades to a 503 JSON when the database is unreachable instead of
                    failing behind session middleware. Take a database backup before every migration, and remember that
                    migrations here are forward-only: a rollback is a new forward migration, never an edited old one.
                </p>
                <p>
                    Finally, decide your observability before you need it at 3 a.m.: OpenTelemetry is configured by
                    environment, the admin console shows live operational metrics with written definitions, and the
                    audit trail plus webhook delivery records answer most "what happened" questions without SSH. The
                    full treatment, including the threat model, is in{' '}
                    <Link href="/docs/deployment-and-security">Deployment &amp; Security</Link>.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    From here, the <Link href="/docs/guide-authentication">Guides</Link> go one module at a time with
                    the reasoning behind each design, the reference section documents every surface precisely, and{' '}
                    <Link href="/docs/rust-api-reference">the Rust API Reference</Link> covers every public item in the
                    codebase. When you start building your own product on top, generate your first module with{' '}
                    <code>saas-kit make:module</code> and keep your code outside the core, so kit upgrades stay a merge,
                    not a rewrite.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-authentication',
        group: 'Guides',
        title: 'Guide: Authentication & Sessions',
        description: 'How registration, sessions, verification and password reset work — and how to rely on them.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Three different problems are usually lumped together under "auth", and separating them is what makes
                    the rest of the system easy to reason about. Authentication proves the user is who they claim to be
                    — here, an e-mail address plus a password that is hashed before it is ever stored. Session
                    management tracks that proof across requests, so the user does not re-authenticate on every page.
                    Authorization — what an authenticated user may actually touch — is a separate layer, covered by the
                    tenancy guide, and keeping it separate is deliberate: a perfectly authenticated user from another
                    tenant must still see nothing of yours.
                </p>
                <p>
                    Around those three sit the flows attackers actually target: e-mail verification, which establishes
                    that the address belongs to the user before it is trusted with resets and invitations, and password
                    reset, which must never reveal whether an address exists. Both use signed, expiring links, and the
                    reset flow answers identically for known and unknown addresses.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Create the account.</strong> Registration runs declarative validation on a typed input
                    struct, hashes the password, creates the user, starts the onboarding workflow exactly once, and
                    sends the signed verification link. Invalid input returns a structured 422 with per-field messages —
                    never a stack trace, never a partial write.
                </p>
                <p>
                    <strong>2. Verify the e-mail.</strong> The link carries the user id and a signed hash. Tampering
                    with either fails verification, and unverified addresses can be re-sent the link from the notice
                    page. In development the message lands in Mailpit; in production it goes through your configured
                    mailer, queued with retries.
                </p>
                <p>
                    <strong>3. Reset a forgotten password.</strong> Requesting a reset always shows the same
                    confirmation, whether or not the address exists, and issues a single-use, expiring token only when
                    it does. This anti-enumeration behavior is the difference between a reset form and a free "is this
                    e-mail a customer?" oracle.
                </p>
                <p>
                    <strong>4. Use the API separately.</strong> Machine access does not reuse the session cookie. API
                    keys and personal tokens are bearer credentials whose SHA-256 hashes are stored; the token guard
                    authenticates the hash, and RBAC then applies exactly as it does in the browser.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/web.rs">{`route.get("/login", auth::show_login);
route.post("/login", auth::login);
route.get("/verify-email/{id}/{hash}", verification::verify);
route.post("/forgot-password", passwords::send_reset_link);
route.post("/reset-password", passwords::reset_password);`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Sessions and API tokens are different credentials for different clients — do not accept the session
                    cookie on API routes or bearer tokens as browser sessions. Password hashing, cookie flags and CSRF
                    protection come from the framework; the kit’s job is to never weaken them, which is why you will
                    find no hand-rolled crypto anywhere in the auth layer.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    If verification e-mails never arrive, check Mailpit (or your mailer) before touching code — the job
                    retries with backoff, so a mail outage looks exactly like a delay. If a reset link reports as
                    invalid, it has expired or been used; request a fresh one rather than extending token lifetimes. If
                    API calls return 401 with a valid-looking key, the key was revoked, expired, or copied with
                    whitespace — only hashes are stored, so staff cannot "look up" a lost key; issue a new one.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/identity-and-sessions">Identity & Sessions (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-tenancy-rbac',
        group: 'Guides',
        title: 'Guide: Multi-Tenancy & RBAC',
        description: 'Membership-proven tenant isolation and five roles, enforced in the backend.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Multi-tenancy in this kit is shared-schema with a strict rule: the tenant is always resolved from an
                    authenticated user’s membership, and never trusted from a client-supplied identifier. A request that
                    names an organization the user does not belong to is indistinguishable from one naming an
                    organization that does not exist — both answer 404. That single decision removes whole classes of
                    information disclosure: no error messages, counts, timings or search results that confirm another
                    tenant’s data exists.
                </p>
                <p>
                    Inside a tenant, five roles — owner, admin, billing, member, viewer — are enforced in the backend on
                    every mutation. Hiding a button from a viewer is a courtesy; refusing the request server-side is the
                    control. Membership changes are themselves guarded: role changes and removals check the actor's
                    role, and ownership transfer preserves a valid-owner invariant so a tenant can never be orphaned.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Resolve the tenant from the user.</strong> Every handler begins by building a
                    TenantContext from the authenticated user and their membership. Handlers that act on a
                    session-selected organization verify that membership at resolution time; there is no code path where
                    a request parameter alone selects the tenant.
                </p>
                <p>
                    <strong>2. Scope every query.</strong> Projects, files, subscriptions, usage, invitations and audit
                    entries are all filtered by organization in the query itself. Search does the same, which is why
                    foreign tenants contribute zero results and zero counts rather than redacted ones.
                </p>
                <p>
                    <strong>3. Gate mutations by role.</strong> Before a write, the handler asks the tenant context
                    whether the role permits the permission (for example files.write or billing.manage). Reads follow
                    the same rule, so a viewer cannot enumerate what they cannot use.
                </p>
                <p>
                    <strong>4. Change membership carefully.</strong> Invitations are hashed, expiring and single-use.
                    Role changes, removals and ownership transfer are audit-logged with actor and target, and the last
                    owner cannot be removed or demoted.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/support/tenancy.rs">{`/// The tenant is always resolved from an authenticated user
/// membership — never trusted from a client-supplied id alone.
let membership = OrganizationMembership::first_where(
    OrganizationMembership::organization_id.eq(organization_id)
        & OrganizationMembership::user_id.eq(user.id),
).await?;
// No membership -> None -> handlers answer 404, never data.`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Tenant isolation is only as strong as the newest query. When you add a model, scope it by
                    organization in the query and add a cross-tenant test that asserts 404 — the suite has examples for
                    projects, files, search and invitations. Treat any unscoped query as a security bug, not a style
                    issue.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    A user who "cannot see" an organization they were invited to has usually not accepted the
                    invitation, or is logged in with a different e-mail than the invited one — the membership binds to
                    the accepting user. A 403 where you expected success is a role problem; a 404 where you expected a
                    record is usually a tenant problem: check which organization is active in the session before
                    debugging the record itself.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/tenancy-and-rbac">Tenancy, Organizations & RBAC (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-billing',
        group: 'Guides',
        title: 'Guide: Billing with Stripe & Asaas',
        description: 'Hosted checkout, signed webhooks, the subscription state machine, and Pix behind one boundary.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    Billing is the module where optimism costs money, so the kit is deliberately conservative. Checkout
                    is hosted by the provider, which keeps card data entirely off your servers. Subscription state
                    inside the app changes only in response to signed webhooks that have been verified, deduplicated by
                    provider event id, and applied to an explicit state machine — never because a browser returned from
                    a success page. Money is stored as integer minor units, so totals and proration never accumulate
                    floating-point error.
                </p>
                <p>
                    Two providers sit behind the same boundary: Stripe for cards internationally, Asaas for Pix in
                    Brazil. Your product code talks to plans and subscriptions; provider differences (checkout URLs,
                    webhook signatures, Pix charges and expiry) stay inside the provider layer. A third "provider", the
                    fake, exists for local development and automated tests — and is refused at boot in production,
                    because a billing system that silently pretends to charge is worse than one that refuses to start.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Configure credentials through typed config.</strong> Keys are read from the typed
                    services configuration populated from your environment — never scattered getenv calls. Set the
                    Stripe secret, publishable and webhook signing secrets, choose test mode first, and restart so the
                    config snapshot is coherent.
                </p>
                <p>
                    <strong>2. Subscribe through hosted checkout.</strong> From Billing & Usage, starting a plan creates
                    a checkout session and redirects. Pay with the provider test instruments (Stripe test card 4242…).
                    Returning to the app does not activate anything by itself.
                </p>
                <p>
                    <strong>3. Deliver and verify webhooks.</strong> Forward events to /api/webhooks/stripe with the
                    Stripe CLI in development, or configure the endpoint in the dashboard in production. Each event
                    signature is verified against the signing secret, its id is recorded for deduplication, and only
                    then is it applied: checkout completion creates the subscription, invoice.paid activates it, payment
                    failure moves it toward past_due, and the recovery workflow takes over from there.
                </p>
                <p>
                    <strong>4. Meter what the plan includes.</strong> Entitlements derive from the active plan;
                    consumption (API requests, AI tokens) is recorded idempotently with per-plan limits enforced in the
                    recording transaction, so billing and metering can never disagree about which period or plan
                    applied.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="terminal">{`stripe listen --forward-to localhost:8000/api/webhooks/stripe
# pay in hosted checkout with 4242 4242 4242 4242 (test mode)
# activation arrives as invoice.paid — never from the redirect`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Webhooks are at-least-once: Stripe will retry, and your handler must be idempotent, which is why
                    event ids are stored before application. Keep the raw provider ids on the subscription for
                    reconciliation, and never edit subscription state by hand in the database — drive it with events, or
                    you will create states the state machine cannot leave.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    Paid but still trialing almost always means the webhook did not arrive or failed signature
                    verification: check the forwarding CLI is running, that the signing secret in .env matches the one
                    the CLI printed for this session (it changes per listen session), and that the app was restarted
                    after editing .env. If the app refuses to boot mentioning the fake provider, the environment is
                    marked production with no real provider configured — set real keys or fix the environment name.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/billing-and-plans">Billing, Plans & Subscriptions (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-workflows',
        group: 'Guides',
        title: 'Guide: Durable Workflows',
        description: 'Steps that persist, sleeps that survive restarts, and recovery after worker kills.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    A durable workflow is a business process that the framework persists step by step: what has run,
                    what it returned, and when to wake up next all live in database tables, not in worker memory. That
                    is the right tool for processes that span minutes to days — onboarding that follows up after three
                    days, a trial that warns before it ends, an export that assembles a tenant’s data, a deletion that
                    must complete even if the deploy happens mid-way. Jobs are for single units of work; workflows are
                    for processes with a past and a future.
                </p>
                <p>
                    Durability changes how you write code. Any step may be the last thing that ran before a crash, so
                    side effects must be idempotent: provisioning checks before it creates, export writes to a
                    deterministic location, deletion tolerates already-deleted rows. In exchange you get semantics that
                    are painful to hand-build: sleeps that do not hold a worker, resumes after restarts, and a complete,
                    inspectable history in the workflow_runs table — the same table the app’s Workflows page shows your
                    operators.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Write steps as idempotent units.</strong> Each step should be safe to run twice, because
                    "exactly once" across a crash boundary is not a promise any queue can keep. Prefer
                    check-then-create, upserts, and unique keys — the onboarding workflow’s ensure_initial_organization
                    is the pattern to copy.
                </p>
                <p>
                    <strong>2. Sleep durably, not in a worker.</strong> run.sleep(3.days()) persists a wake time and
                    releases everything. The worker pool stays free for real work, and a restart during the sleep
                    changes nothing about when the run resumes.
                </p>
                <p>
                    <strong>3. Start workflows exactly once.</strong> Dispatch with a unique key tied to the business
                    event (one onboarding per user, one deletion per organization request). The store enforces
                    uniqueness, so redelivered events cannot fork a second process.
                </p>
                <p>
                    <strong>4. Operate from the runs table.</strong> The Workflows page in the app lists runs, statuses
                    and errors from workflow_runs. A failed run tells you which step failed; fix the cause, and the run
                    persisted context is your evidence — do not delete runs to "clean up", they are the audit trail of
                    the process.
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
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Prove durability to yourself once: start onboarding for a fresh user, kill the queue worker
                    mid-sleep, restart it, and watch the run resume — the kit’s recovery drill does exactly this in
                    tests. Workflows that must act at a wall-clock moment (trial ending) should compute wake times from
                    persisted timestamps, not from when the step happened to execute.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    A run stuck in waiting usually means no worker is consuming the workflow queue — check queue:work is
                    running and pointed at the same database and Redis. A run that fails at the same step repeatedly is
                    telling you the step side effect is not replay-safe or its input went stale; read the stored error
                    on the run before changing code, and fix the step rather than deleting the run.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/workflows-and-queues">Workflows, Queues & Scheduler (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-files',
        group: 'Guides',
        title: 'Guide: Files & Signed Downloads',
        description: 'Tenant-namespaced private files, plan byte limits, and expiring download URLs.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    File handling combines three concerns that demos usually fake and production cannot: isolation (a
                    tenant must never reach another tenant’s objects), economics (storage is a plan dimension, so byte
                    limits belong in the upload path, not in a monthly report), and distribution (downloading a private
                    file needs a credential that expires). The kit’s answers are respectively: tenant namespacing with
                    membership-checked access, plan byte limits enforced before storage, and signed download URLs with a
                    five-minute lifetime.
                </p>
                <p>
                    Storage itself is deliberately boring: the S3-compatible disk runs against MinIO locally and real S3
                    in production with no code change, and an orphan-cleanup job prunes objects whose database rows are
                    gone, so abandoned uploads and deleted tenants do not leak storage forever.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Upload inside the tenant namespace.</strong> Uploads from Files (or the API, base64) are
                    authorized against the tenant, measured against the plan byte limit, and stored under
                    tenants/&lt;organization&gt;/…. The StoredFile row and the object are written as one logical
                    operation; a rejected upload stores nothing.
                </p>
                <p>
                    <strong>2. Download through signed URLs.</strong> Downloads mint a signed URL valid for five
                    minutes. Anyone holding the link can use it until it expires — treat links like short-lived
                    passwords, and prefer re-minting over extending lifetimes.
                </p>
                <p>
                    <strong>3. Enforce privacy in the handler.</strong> Every file operation resolves the tenant from
                    membership and checks the record belongs to it. Foreign ids answer 404, identical to missing ones,
                    so id enumeration learns nothing.
                </p>
                <p>
                    <strong>4. Let cleanup prune orphans.</strong> The scheduled job removes objects with no database
                    row. If you delete tenants or files in bulk, run it on demand rather than reaching into the bucket
                    by hand.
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
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Signed URLs move access control from "who asks" to "who holds the link" for five minutes. That is
                    the right trade for downloads and previews, and the wrong one for anything resembling a permanent
                    share feature — build sharing as its own authorized record, not as a longer-lived URL.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    Uploads rejected with a limit error mean the plan byte budget for the tenant is exhausted — check
                    usage on Billing & Usage before raising limits blindly. A 404 on a file you just uploaded is almost
                    always a tenant mismatch: confirm the active organization in the session matches the one used at
                    upload. If objects accumulate, verify the orphan-cleanup job is scheduled and the worker is running.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference: <Link href="/docs/files-and-storage">Files & Storage (reference)</Link>.
                </p>
            </>
        ),
    },
    {
        slug: 'guide-ai-gateway',
        group: 'Guides',
        title: 'Guide: AI Gateway & Metering',
        description: 'Per-organization encrypted keys, streamed replies, and token metering before calls.',
        toc: [
            { id: 'concepts', label: 'Concepts' },
            { id: 'steps', label: 'Steps' },
            { id: 'example', label: 'Example' },
            { id: 'good-to-know', label: 'Good to know' },
            { id: 'troubleshooting', label: 'Troubleshooting' },
            { id: 'next-steps', label: 'Next steps' },
        ],
        body: (
            <>
                <h3 id="concepts">Concepts</h3>
                <p>
                    The AI gateway exists so your product can offer AI features without hard-wiring one provider into
                    your domain code or one API key into your deployment. Each organization may bring its own provider
                    key — stored encrypted at rest — and the gateway speaks to the provider behind a single boundary,
                    persists conversations with their history, streams replies to the playground and the API, and,
                    critically, meters tokens per tenant through the same idempotent metering that governs API usage, so
                    plan limits apply to AI spend exactly like anything else.
                </p>
                <p>
                    Equally important is what the gateway refuses to do: with no provider configured it reports the
                    missing configuration instead of inventing answers. There is no silent fake in production paths,
                    because a demo that pretends to call a model teaches operators to trust output that never came from
                    one.
                </p>
                <h3 id="steps">Steps</h3>
                <p>
                    <strong>1. Configure the provider per organization.</strong> Set the provider, model and key under
                    the AI settings (API: PUT /v1/ai/config). The key is encrypted before storage and never returned by
                    the API again — reads show configuration state, not secrets. Platform-level defaults can come from
                    the environment for single-tenant deployments.
                </p>
                <p>
                    <strong>2. Chat with history and streaming.</strong> The playground posts to the chat endpoints;
                    replies stream when the provider supports it, and the conversation is persisted with its messages so
                    context survives page reloads and can be audited later. Token counts are captured from the provider
                    response.
                </p>
                <p>
                    <strong>3. Meter before you trust the bill.</strong> Consumption is recorded against the
                    organization with an idempotency key per request. A retried request does not double-charge the
                    tenant allowance, and a tenant over its plan limit is refused before the provider call is made —
                    enforcement order matters, or limits leak money.
                </p>
                <p>
                    <strong>4. Read usage where you read all usage.</strong> AI tokens surface on Billing & Usage
                    alongside API requests. If a tenant disputes usage, the underlying usage records — metric, amount,
                    period, key — are the evidence, not a dashboard screenshot.
                </p>
                <h3 id="example">Example</h3>
                <CodeBlock file="src/routes/api.rs">{`route.post("/v1/ai/chat", ai::api_chat);
route.post("/v1/ai/chat/stream", ai::api_chat_stream);
route.get("/v1/ai/config", ai::show_config);
route.put("/v1/ai/config", ai::update_config); // BYOK, encrypted`}</CodeBlock>
                <h3 id="good-to-know">Good to know</h3>
                <p>
                    Upstream token-level streaming depends on the provider and model; where upstream streaming is
                    unavailable the gateway still persists the conversation and meters the completed call. Design your
                    UI for "reply arrives progressively when possible", and never promise per-token streaming in your
                    own marketing that the provider cannot guarantee.
                </p>
                <h3 id="troubleshooting">Troubleshooting</h3>
                <p>
                    "AI is not configured" means neither the organization key nor platform defaults are set — add one
                    under AI settings and reload. A chat that fails mid-stream leaves the conversation persisted up to
                    the failure; retrying creates a new metered request, so do not auto-retry in a tight loop. Usage
                    that looks double-counted after a timeout is usually two distinct requests with distinct idempotency
                    keys; check the keys before suspecting the counter.
                </p>
                <h3 id="next-steps">Next steps</h3>
                <p>
                    Reference:{' '}
                    <Link href="/docs/entitlements-and-metering">Entitlements & Usage Metering (reference)</Link>.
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
