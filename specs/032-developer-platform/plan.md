# Implementation plan for SPEC-032

## Boundaries

Use the optional `developer-platform` Cargo feature and the existing Kit application, PostgreSQL connection, session middleware, queue worker, scheduler and audit log. Keep HTTP endpoints, jobs and the second migration directory out of disabled builds. The two integrations are a trusted consumer configuring Rust capabilities before boot and a separate Node application using the public installation API. Only the trusted host executes business code.

## Order and ownership

| Order | Owner and files | Contract for the next step |
| --- | --- | --- |
| 1 | Integration, `src/app.rs`, `src/support/developer.rs`, shared models and configuration | Opt-in schema, exact scope registry, installation grant and callback types |
| 2 | Registry, `registry.rs` actions and handlers | Enrolled publisher, immutable release, branch, sandbox and generation change |
| 3 | OAuth, `oauth.rs` actions and handlers | One-use consent, PKCE code exchange, client and installation generations |
| 3 | Distribution, `market.rs` actions and handlers | Independent review, publication and exact paid terms |
| 3 | Events, `events.rs` actions and handlers, `src/jobs/app_delivery.rs` | Transactional fan-out, signed delivery, attempt history and recovery |
| 4 | Integration, developer module roots, routing, proposals, launch and projections | Active grants, approval and idempotency checks shared by service and agent clients |
| 4 | Interface, `resources/js/pages/Developer`, OpenAPI, SDK and demo in separate paths | Session management, consent and installation HTTP resources |
| 5 | Acceptance and integration, `tests/dp_*.rs`, `e2e/developer-platform.mjs` | Exercise isolated profiles, live callbacks and operator paths against the assembled tree |

The [validation guide](../../docs/developer-platform/validation-07.md) covers the enabled and disabled builds.

## Operations

Back up an existing tenant database before opting in. Apply the six forward migrations once. Run HTTP, workers and scheduler with matching settings. A rollback drains platform deliveries, disables the feature in all three processes and leaves the tables in place. A release correction uses a higher version and new consent. The [operator guide](../../docs/developer-platform/README.md) covers rollout and diagnostics.

See [ADR-017](../../docs/decisions/adr-017-developer-platform.md), [framework choices](research.md), [acceptance](acceptance.md) and [verification](verification.md).
