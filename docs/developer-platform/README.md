# Developer Platform

The optional Developer Platform lets an external service or agent request access to one Kit organization and branch. The organization manager consents to a release and its scopes. The app uses an installation bearer token over HTTP, and the Kit host runs approved business actions.

## Get started on loopback

Use the [Kit prerequisites](../../README.md#quick-start), a disposable PostgreSQL database and an unused local port. In a fresh checkout, run `cargo run --locked --bin saas-kit -- setup` to create `.env`. Set `DATABASE_URL` to the disposable database, `APP_ENV=local`, `APP_URL=http://127.0.0.1:18123`, `SERVER_HOST=127.0.0.1`, and `SERVER_PORT=18123`. Use `QUEUE_CONNECTION=database` with the same database and `DB_QUEUE` name in each process. For the demo receiver on port 18124, set `DEVELOPER_LOCAL_WEBHOOK=http://127.0.0.1:18124/webhook` before starting Kit processes.

Set `REVERB_HOST=127.0.0.1` before the frontend build. Keep the example's local Reverb settings and their matching `VITE_REVERB_*` variables together. Use distinct unused ports above 1023. The external app needs only its own [six environment variables](sdk.md#run-the-example). Run it in a separate shell without Kit database settings or `APP_KEY`.

```sh
npm ci
npm run build
cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- key:generate
cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- migrate
cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- serve --host 127.0.0.1 --port 18123
```

For a seeded login, run `cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- db:seed` against the disposable database and use the synthetic account from the [browser E2E guide](e2e.md#inputs).

Run the worker and scheduler in separate terminals with the same configuration.

```sh
cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- queue:work
cargo run --locked --features developer-platform --bin laravel-rust-saas-kit -- schedule:work
```

1. **Register the app.** Sign in with a verified Kit account, complete MFA and select an organization where you have `ApiManage` permission. Follow **Developer platform** to `/developer`. If the link is missing, check the enabled build, email verification and active organization, then reload. Under **Applications**, select **Enroll as a developer**, then **Create application** with visibility **Private** and kind **Agent**. Create a draft with version number `1`, API version `v1`, a short release description, price `0`, currency `USD`, and scopes `installation.read`, `actions.invoke`, `events.manage` and `events.read`.
2. **Create a client and test tenant.** In **OAuth clients**, add a development client with the exact callback `http://127.0.0.1:18124/callback`. Capture the one-time secret in the demo app's environment. Under **Installations → Test tenants**, select **Create sandbox**. Switch to that organization using the Kit organization switcher, then select **Create branch** under **Installations → Branches**.
3. **Install from the external app.** Set `PLATFORM_ORIGIN` to the Kit origin, `DEMO_PORT=18124`, and supply `CLIENT_ID`, `CLIENT_SECRET`, `RELEASE_ID` and `BRANCH_ID`. Use the IDs shown in **Releases** and **Branches**. Run `node examples/external-app/demo.mjs`, open the printed install URL in the signed-in browser, and inspect the organization, branch, release and scopes on the consent screen before approving. The app validates callback state, exchanges the code with PKCE and uses the version and target IDs returned with its token.
4. **Exercise the grant.** In the demo terminal, run `read`, `subscribe` and `note Hello from the sandbox` in that order. In the sandbox dashboard, open **Installations → Action approvals**, inspect the proposed input, and select **Approve action**. Inspect the result with `action <id>`, `deliveries` and `stats`. **Activity** shows installation usage and recent app audit events. Use `revoke` then `read` to check token revocation, and **Uninstall** under **Installed applications** to remove the grant.

See the [SDK and manual demo guide](sdk.md) for app-side setup and verification.

## Release and installation lifecycle

| Client and app | Eligible tenant and release |
| --- | --- |
| Development | Draft or released version in a sandbox sponsored by the publishing organization. |
| Production, private | Released version in the publisher's own non-sandbox organization. |
| Production, public | Released version in a non-sandbox organization. |

- **Install directly.** In Marketplace, choose a branch, review the exact scopes and terms, then confirm. Connect through the publisher for API credentials before approving billing. See [installation and optional settlement checks](market.md).
- **Publish.** Publish a private draft in **Applications → Releases**. For a public app, select **Submit for review**. A platform administrator outside the publishing organization approves or rejects it in **Marketplace → Release review queue**. The publisher then selects **Publish release**. The directory shows the highest released version of each active public app with a production client. Use the listed client and release IDs in the app's OAuth flow.
- **Upgrade.** Draft a higher release number and choose its API version, scopes and terms. An installation stays pinned until a manager consents to the selected release and its permissions. The new consent replaces the old grant. Register webhook subscriptions and extensions again for the new generation. Use the returned API version in every path. The `v2` installation response adds `app` metadata to the `v1` fields.
- **Approve paid terms.** An owner or administrator can select **Approve billing terms** under **Installed applications**. The separate Billing role can approve an exact quote through the [billing endpoint](market.md). A paid public production grant needs this approval for its current release and installation generation before resource calls succeed. The local ledger records the approved allocation in minor units.
- **Withdraw access.** A tenant manager can uninstall. The app can revoke an individual token at `POST /api/platform/oauth/revoke`. The publisher can use **Revoke tokens** to invalidate a client's current codes and tokens or **Rotate secret** to replace the secret and invalidate its codes and tokens. A platform administrator can suspend the app from **Marketplace**. After reinstatement, rotate its client credentials and obtain fresh installation consent.

See the [registry](registry.md), [OAuth](oauth.md) and [marketplace and billing](market.md) contracts.

## Operator reference

- **Rollout.** Build with `--features developer-platform` (which includes `pro`). Back up the target database and run `migrate` once with the enabled binary before routing requests to it. Use the same artifact and capability registrations for HTTP, workers and the scheduler. Pilot with a private sandbox and verify consent, tenant isolation, revocation and delivery. Before disabling the feature, stop platform intake and drain platform deliveries while the enabled worker and scheduler are still running. Roll HTTP and background processes back together and retain the platform tables.
- **Production settings.** Use `APP_ENV=production`, `APP_DEBUG=false`, a canonical HTTPS `APP_URL`, and explicitly trusted proxy addresses if behind a proxy. Store `APP_KEY` securely and share it across processes in the same environment so workers can decrypt the delivery outbox. Keep app client secrets, bearer tokens and signing secrets server-side and out of logs. Webhook receivers use public HTTPS. The exact loopback exception requires a development installation and `APP_ENV=local` or `testing`. OAuth callback registration is independent.
- **Queue and recovery.** Use an asynchronous queue and run `queue:work` on the configured connection and queue. Use `schedule:work` locally or invoke `schedule:run` every minute in production. `schedule:list` shows the recovery task, which requeues up to 64 overdue deliveries per pass. Restart long-running workers after upgrading the binary. With a shared cache, `queue:restart` signals workers to exit gracefully so the supervisor can start their replacements.
- **Investigate delivery.** Read `GET /deliveries` and `GET /deliveries/{id}/attempts` under the installation API. `queue:failed` inspects framework job failures. Use delivery and attempt states to distinguish receiver errors from cancelled grants or infrastructure failures. The outbox caps transient delivery failures at three claims, independently of framework job retries. Verify the signature on the raw body and persist a deduplication receipt before acknowledging with a 2xx.
- **Investigate access.** Check the active organization and role for session routes. For bearer requests, confirm the consent generation, scopes and exact version and target IDs returned at exchange. Check billing approval for paid production grants. `DEVELOPER_REQUESTS_PER_MINUTE` defaults to 60 per installation in fixed one-minute windows. On 429, back off and inspect **Activity** for the installation's usage counters.

See the [installation API](api.md) and the [delivery contract](events.md), including per-attempt responses. The [OpenAPI document](../../specs/032-developer-platform/contracts/openapi.json) is also served at `GET /api/platform/openapi.json`.

## Verification and review

Start with the [browser runbook](e2e.md), [measured results](../../specs/032-developer-platform/verification.md) and [Laravel Rust 0.7 validation](validation-07.md). The [reference comparison](shopify-evidence.md) separates the public Shopify documentation from behavior exercised in this Kit.

## Register capabilities in a consumer host

Put these registrations in your Kit-based host binary. Call `install()` once at startup, before configuring the application or otherwise accessing the host registry, across all command modes. Start with `Capabilities::kit()` to retain the built-in capabilities. An external app uses registered names through the HTTP contracts.

```rust
use app::actions::developer::events;
use app::support::developer::{Action, ApprovedAction, Capabilities, Execution};
use serde_json::{Value, json};

fn validate_echo(input: &Value) -> bool {
    input.as_object().is_some_and(|fields| {
        fields.len() == 1
            && fields
                .get("message")
                .and_then(Value::as_str)
                .is_some_and(|message| !message.trim().is_empty() && message.len() <= 200)
    })
}

fn execute_echo(approved: ApprovedAction) -> Execution {
    Box::pin(async move {
        let event_id = format!("echo-{}", approved.action_id);
        events::emit_for(
            &approved.grant,
            "demo.echoed",
            &event_id,
            json!({"action_id": approved.action_id}),
        )
        .await?;

        Ok(approved.input)
    })
}

fn main() -> std::process::ExitCode {
    let mut host = Capabilities::kit();
    host.scope("demo.echo");
    host.scope("demo.events.read");
    host.scope("demo.home");
    host.action(
        "demo.echo",
        Action {
            scope: "demo.echo",
            validate: validate_echo,
            execute: execute_echo,
        },
    );
    host.event("demo.echoed", "demo.events.read");
    host.extension("demo.home", "demo.home");
    host.install();

    app::configure().run()
}
```

- **Actions.** Include `actions.invoke` and `demo.echo` in the release and grant. Propose `demo.echo` with `{"message":"hello"}` and a stable idempotency key via `POST /actions` on the installation API. The executor runs inside the approval transaction after a manager approves the exact input. For a real business mutation, use organization, branch and installation IDs from `approved.grant`, apply the host's resource policy, and return a bounded JSON object.
- **Events.** Include `events.manage` and `demo.events.read` to subscribe to `demo.echoed`. Publish inside the business transaction with a stable event ID. `emit_for(&grant, topic, event_id, payload)` targets one installation generation. `emit(organization_id, branch_id, topic, event_id, payload)` is for data all authorized subscribers on that branch may receive. Both return `laravel::Result<usize>` counting newly created deliveries.
- **Extensions.** Grant `extensions.read`, `extensions.write` and `demo.home`. Register the point with `POST /extensions` on the installation API using `{"point":"demo.home","label":"App home","path":"/home"}`. A manager opens it from **Installations → Extensions**. The launch iframe uses the client's HTTPS callback origin, on a hostname different from the Kit. The app server redeems the 60-second, one-time ticket with its installation bearer token.

See [the platform architecture decision](../decisions/adr-017-developer-platform.md), [specification](../../specs/032-developer-platform/spec.md), and [current verification status](validation-07.md).
