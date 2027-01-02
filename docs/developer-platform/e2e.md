# Run the external app against the local Kit

The driver opens a fresh headless Chromium session, enrolls the seeded user in MFA, installs a private agent in a sandbox and exercises the external app over HTTP. It owns the demo listener and closes it and Chromium on exit. Run the Kit HTTP server and a database queue worker separately. Build the frontend with the same local `VITE_REVERB_*` values as the Kit. Use the default cookie banner setting for this scenario.

## Inputs

| Input | Required value or state |
| --- | --- |
| Kit | A fresh, disposable, migrated database with the default `db:seed`, the full Kit and the developer-platform feature enabled. Serve the built frontend assets from the Kit origin. |
| User | The default factory user `test@example.com` with password `password`, verified email, current legal records and no existing MFA enrollment. Its first dashboard visit resolves its owner organization. |
| Runtime | Node matching the root package engines, installed root dependencies including `@playwright/test`, and the corresponding Playwright Chromium browser. Use a clean environment with Playwright debugging, tracing and HTTP debug logging off. |
| `BASE_URL` | Bare IPv4 loopback Kit origin, e.g. `http://127.0.0.1:18123`. Use an ephemeral server reserved for this run. |
| `DEMO_PORT` | Distinct, available TCP port from 1024 to 65535, e.g. `18124`. The demo binds `127.0.0.1` on that port. |
| `DEVELOPER_LOCAL_WEBHOOK` | Exactly `http://127.0.0.1:<DEMO_PORT>/webhook` in the Kit server, worker and driver environments. The developer client registers `/callback` on the same demo origin. |
| Queue | A running worker connected to this Kit's isolated database and queue, including delayed retries. Keep it running for the entire test. |
| Platform fixtures | Register the standard `installation.note` approval-required action, `action.completed` topic and the four scopes below. The installation's read quota must accommodate the 12-read sample and the functional assertions. |

With the server and worker already running, invoke from the integration checkout using the reserved ports. For example, in PowerShell run

```powershell
$env:BASE_URL = 'http://127.0.0.1:18123'
$env:DEMO_PORT = '18124'
$env:DEVELOPER_LOCAL_WEBHOOK = 'http://127.0.0.1:18124/webhook'
node e2e/developer-platform.mjs
```

## Run the separate command-line app

Repeat the setup with a new seeded database and isolated worker. Keep the driver free of database and Kit application credentials. Run `node e2e/developer-platform.mjs --cli` using the same three driver settings. This mode starts the documented `examples/external-app/demo.mjs` executable as a separate Node process with only its six app settings. It passes the one-time client secret in the child environment and sends console commands over standard input.

The browser creates the registration, completes consent and approves an actual proposal. The child reads the branch, discovers the action, subscribes and submits a note. The driver checks completion, one accepted signed event, one delivery log, a 401 after revocation and dashboard uninstall. The CLI exits through `quit`. It uses the normal successful receiver. The default run below starts the same app module in the driver process and adds denial, replay, a deliberate delivery failure, retry and timings.

## What the default run checks

1. The browser logs in, enrolls with the displayed TOTP setup key, continues past the recovery-code screen and follows the visible dashboard link to `/developer`. It checks HTTP 200 and the Developer dashboard heading. Web mutations use the current session and the Kit's `XSRF-TOKEN` cookie in the `X-XSRF-TOKEN` header.
2. The browser submits the developer enrollment form, registers a private `agent` app and creates draft release 1 using `v1`, zero USD minor units and `actions.invoke events.manage events.read installation.read`. The browser uses the client form to register the exact demo callback. The driver checks that the one-time secret matches the response, closes the dialog and checks that the secret disappears before passing it to the in-memory demo.
3. The author submits the sandbox form, switches into it via `POST /organizations/{organization}/switch` and creates a branch through the dashboard. A second tab in the same browser context opens the demo's `/install`, displays the named app on the Kit consent screen and clicks approval. The demo exchanges the authorization code and redirects the browser to `/connected`.
4. The demo reads the installation and verifies the selected organization, branch and scopes. The driver times twelve further sequential reads of that same installation with `process.hrtime.bigint()` and checks the installation ID on each response. The sample measures warm local SDK-to-Kit round trips, including JSON decoding.
5. The demo uses the installation grant to discover actions through the SDK. The driver checks that the returned list includes `installation.note` and declares that approval is required. The demo subscribes to `action.completed` before proposing either note.
6. The demo proposes the first note. The driver reads its pending state, checks the input in its proposal row, selects **Deny action** in the manager's dashboard and confirms the decision. Reading the proposal and replaying the same note with the original key both return the same ID, `denied` status and null output. The delivery log is empty and all receiver counters are zero.
7. The demo proposes a different note with a different key. The driver checks its pending state and the displayed input, selects **Approve action** in the matching proposal row and confirms the decision. It reads the completed state and verifies that replaying the same note and key returns the same action ID.
8. The demo deliberately returns HTTP 503 for the first valid signed delivery. The driver allows 90 seconds for the queue to retry. It checks one receiver failure, one accepted event and one log row for the subscription, with the topic, the approved action's event ID, two attempts and final HTTP 200. It checks the per-attempt API history and the dashboard delivery row, and reads the first proposal again to verify it is still denied.
9. The demo revokes its bearer token. Installation reads and action discovery then both return HTTP 401. The manager confirms **Uninstall** in the dashboard and checks its persisted `uninstalled` status in the tenant's list.

Success prints one JSON record with installation read timings, discovered actions and their approval requirement, the denied note's final status, delivery attempts and HTTP codes, and receiver counters. A failed step exits nonzero with a stage label. Callback URLs, session material, one-time client secrets, tokens and raw responses stay out of the report. The local latency sample has no pass/fail threshold.

The standalone `node examples/external-app/demo.mjs` CLI also exposes `actions`. After connecting, run `actions` and `subscribe`, then submit a `note`. Deny it on the Kit dashboard and use `action <id>`, `deliveries` and `stats` to inspect the outcome before submitting a second note for approval.

Use a fresh database for each run, including after a failure. Enrollment changes the synthetic seed user's MFA state, and the app and installation history persist for inspection. The driver requires no database connection or credentials file. Its live result is available only after running it against an integrated Kit and worker.

## Embedded launch acceptance

With the disposable PostgreSQL test environment configured, set DP_BROWSER_FRAME=1 and run
`cargo test --locked --features developer-platform --test dp_runtime launch_tickets`.
Install the project Node dependencies, Playwright Chromium and OpenSSL first. DP_CHROME and DP_OPENSSL optionally select installed executables.

Rust passes the generated launch HTML on stdin. The test serves it over HTTPS on localhost and the publisher on 127.0.0.1 at an ephemeral port with a temporary certificate accepted only in that browser context. The fixture substitutes the registered example origin and reproduces the frame restriction locally. The sandboxed script reads the fragment without a referrer and sends the result back to Rust via a private child-process pipe. Rust checks the exact ticket, rejects it as an API token and on another installation, then tests redemption, replay and expiry. Never run the child directly with production HTML. The publisher is a fixture and the redemption runs through the Kit HTTP test client.

Run `node e2e/marketplace-install.mjs` at the project root for the isolated Marketplace UI check. Set DP_CHROME if using a locally installed Chrome. The Vite fixture renders the real directory and intercepts requests. It checks cancellation, stale quote handling, the exact branch consent body and CSRF header. Server acceptance is in dp_runtime.
