# Verification for SPEC-032

See [Laravel Rust 0.7 validation](../../docs/developer-platform/validation-07.md) and [acceptance](acceptance.md). The following measurements describe an earlier implementation on Kit v0.3.0.

## Cut 17

On 15 December 2026 the corrected code passed 216 enabled Rust tests (29 platform tests in seven integration files), 186 default and 77 minimal. These are separate full runs with the flags below. All three profiles passed Clippy with warnings denied and rustdoc with missing documentation denied. The existing bare URL warning remains. Formatting, frontend types, lint and build, all 13 SDK tests, strict OpenSpec and structural checks passed.

| Local Chromium run | Verified owner | Unverified owner | Passed |
| --- | --- | --- | --- |
| Enabled | Visible link on the first visit, dashboard heading and 200 | No link, direct 403 | 6 |
| Default | No link, direct 404 | No link, direct 404 | 6 |
| Minimal | No link, direct 404 | No link, direct 404 | 2 |

The enabled and default runs used the five smoke scenarios and an isolated seeded owner case. Minimal ran the two navigation cases. Temporary browser assertions checked direct status. The committed [registration smoke](../../e2e/smoke.spec.ts) checks absence, the [external driver](../../e2e/developer-platform.mjs) follows the verified link, and [registry](../../tests/dp_registry.rs) and [disabled](../../tests/dp_disabled.rs) tests check the server contract. The first enabled probe exposed a missing link during initial organization creation. The table reports the runs after correcting that response.

Both external modes passed again with fresh databases and queues. The browser exercised denial, approval, 503 → 200 and one accepted event. Twelve warm reads took 4.79 / 6.02 / 16.48 ms minimum, median and maximum. The separate CLI completed an approved action, received one event and got 401 after revocation. The rollout digest and resource samples below remain measurements of the earlier checkpoint.

The [scope review](acceptance.md) maps the original requirements to AC-001–008 and the navigation regression to AC-009. The rerun included enrollment, private and public releases, sandbox and production separation, scoped consent, tenant isolation, version changes, rotation and revocation, review and suspension, paid allocations, custom actions, launch tickets, event recovery, quotas and audit assertions. No live service, real payment or third-party hosted iframe was exercised.

## Environment

Windows, Rust and Cargo 1.100.1, locked laravel-rust 0.1.4, Node 24.14.1, Chromium and an isolated PostgreSQL 16.16 cluster on IPv4 loopback. The integration build used two Cargo jobs, two Rust test threads, an 8 MiB test stack, separate target and intermediate build directories, local caches and disabled debug symbols. Tests used synthetic data. The HTTP runs used separate seeded databases, unique database queue names and dedicated ports. Chromium allowed only the Kit and demo origins for the platform scenarios.

## Checks

| Check | Local result |
| --- | --- |
| `cargo test --locked --offline --features developer-platform` | 215 passed, zero failed, including 28 database-backed platform tests in seven enabled files |
| `cargo test --locked --offline` | 186 passed, including five disabled-platform tests |
| `cargo test --locked --offline --no-default-features` | 77 passed, including the same five disabled-platform tests |
| `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings` | Formatting and lint checks, including Clippy with the feature and with no default features |
| `npm run types:check`, `npm run check`, `npm run build` | Passed. The frontend check covered 77 formatted files and 58 linted files |
| `npm --prefix developer-sdk test` | 13 passed across the descriptor, SDK operations and receiver. SDK declarations also passed strict TypeScript with NodeNext resolution |
| `openspec validate add-developer-platform --strict --no-interactive` | Valid change |
| `sh scripts/check-sdd.sh`, `sh scripts/check-licensing.sh` | Structural and MIT checks |
| [Existing Playwright smoke suite](../../e2e/smoke.spec.ts) | Five passed against the enabled server. One Chromium worker, 1600 × 1600 viewport, cookie consent on, local Reverb build variables, no external connections |

Profile totals overlap. The existing conditional S3 emulator test can return early when the local emulator is absent. These counts make no claim about external services. The enabled rustdoc check with missing documentation denied reported a pre-existing bare URL warning in `src/support/asaas.rs`.

## Rollout rehearsal

1. Start an isolated empty database. Migrate with the default artifact (30 migrations), seed fixtures and check that `developer_apps` is absent. Read all rows in `users`, `organizations`, `organization_memberships` and `projects` ordered by ID. Require a nonempty result for each and compute a SHA-256 digest over their serialized content.
2. Run the enabled artifact on that database. Exactly five new migrations ran. The developer table appeared and the four-table digest matched.
3. Repeat with the enabled artifact, then the disabled artifact. Both reported no pending migrations. Each step retained the optional tables and reproduced the original digest. Disabled builds also omitted the developer routes, job, recovery schedule and schema on fresh databases.
4. Launch the enabled HTTP server and worker against the upgraded database. Compare the response body at `/api/platform/openapi.json` byte for byte with the checked-in [contract](contracts/openapi.json), then exercise the app. The response matched.

## Real HTTP and browser runs

Follow [the runbook](../../docs/developer-platform/e2e.md) with fresh fixtures for each mode. The demo received no database URL or Kit encryption key.

- `node e2e/developer-platform.mjs` registered the private agent through the dashboard, checked that the one-time secret disappeared after closing, provisioned a sandbox and branch, approved a PKCE grant and read the scoped installation. A rejected proposal stayed denied on replay. An approved proposal produced one logical event. The real database worker received HTTP 503 and retried to 200. The receiver reported one failed attempt, one accepted event and zero duplicates. Both attempt records and the dashboard row matched. Revocation caused 401 on reads and discovery, then dashboard uninstall persisted.
- `node e2e/developer-platform.mjs --cli` launched [the external executable](../../examples/external-app/demo.mjs) in its own Node process with the six documented settings. It discovered an approval-required action, submitted a note, observed completion after browser approval, accepted one signed event and returned 401 after revocation. Uninstall and child shutdown succeeded.
- Separate fixture tests exercise duplicate reception, signature mismatch and stale messages. The database tests exercise rollback, duplicate actions, interrupted first and final claims, a three-claim failure, stale permissions, suspension through reinstatement, two installations sharing a branch and a custom host action. The paid public release, v2 upgrade and embedded launch are HTTP feature tests. No third-party HTTPS app or payment service ran.

## Resource sample

| Observation | Default | Enabled |
| --- | ---: | ---: |
| Local unoptimized executable, debug symbols off | 77.90 MiB | 82.86 MiB |
| Combined server and worker working sets after warmup | 68.20 MiB | 69.05 MiB |
| Observed idle period | 9.26 s | 9.90 s |
| CPU time increase for the pair during that period | 0.00 s | 0.00 s |

The last enabled run made twelve sequential warm SDK reads of the same installation. Minimum, median and maximum were **7.56 ms, 12.99 ms and 26.37 ms** including response decoding. A previous run of the same backend measured a 13.43 ms median. During the final run the two Kit processes recorded individual peak working sets of 52.25 and 37.66 MiB.

For these samples, warm the server with three readiness calls, record each Kit process's CPU time and working set, wait at least 8.5 seconds, sample again and then run the driver. Use a database worker with one-second polling. The snapshots exclude the scheduler, database, Node and browser. The enabled scheduler scans for up to 64 eligible deliveries each minute. The short sample cannot establish zero ongoing cost or production throughput. A separate rate-limit test granted 60 requests, rejected request 61 with 429, kept a sibling installation usable and verified window reset.

## Operating limits

The [reference comparison](../../docs/developer-platform/shopify-evidence.md#what-shipped-in-the-local-kit) records differences and explicit boundaries. Local allocations never move money. Real payout rules, production sizing, merchant storefronts, arbitrary hosted code and authenticated Shopify interactions were outside the exercise. No deployment, push or external pull request was performed.
