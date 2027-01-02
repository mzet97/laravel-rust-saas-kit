# External app and JavaScript SDK

## Integration driver contract

Import `startDemo` from `examples/external-app/app.mjs`. Call `await startDemo({ platformOrigin, port: 0, failFirstDelivery: true })` to bind a fresh IPv4 loopback port. Register `demo.redirectUri` (exactly `${demo.origin}/callback`) on the synthetic development client. Then call `demo.configure({clientId, clientSecret, releaseId, branchId})`. Open `${demo.origin}/install` in the signed-in browser and complete the Kit consent form. The browser must return to the app with its original callback cookie. Always call `await demo.close()` on teardown.

After the callback, the driver can call `await demo.installation()`, `await demo.actions()`, `await demo.subscribe()`, `await demo.note(text, idempotencyKey)`, `await demo.action(id)`, `await demo.deliveries()`, `await demo.attempts(id)` and `await demo.revoke()`. Subscription returns only the ID to the driver. Revocation uses the OAuth credentials. `demo.stats()` returns numeric `accepted`, `duplicates` and `failed` counts. The receiver at `${demo.origin}/webhook` can return one deliberate HTTP 503 before accepting the retried event when `failFirstDelivery` is true.

## Platform HTTP contracts

| SDK method | HTTP operation | Required scope | Result |
| --- | --- | --- | --- |
| `client.beginAuthorization({ releaseId, branchId, scope })` | Browser GET `/developer/authorize` | Signed-in Kit session | Consent URL and a one-time exchange function |
| `flow.exchange(callbackUrl)` | POST `/api/platform/oauth/token` | Confidential client with S256 PKCE | Installation grant |
| `client.revoke(token)` | POST `/api/platform/oauth/revoke` | Confidential client | Successful HTTP status |
| `installation.read()` | GET installation base | `installation.read` | Installation coordinates, API version and scope array. v2 also includes app details. |
| `installation.actions()` | GET `/actions` | `actions.invoke` | Available action names and `approval_required: true` |
| `installation.invoke(action, input, idempotencyKey)` | POST `/actions` | `actions.invoke` and the registered action scope | Proposal ID, action, status and nullable output |
| `installation.action(id)` | GET `/actions/{id}` | `actions.invoke` and the registered action scope | Current proposal status and output |
| `installation.webhooks()` | GET `/webhooks` | `events.manage` | Active subscriptions for the current installation generation |
| `installation.subscribe(topic, url)` | POST `/webhooks` | `events.manage` and the registered topic scope | Subscription ID and one-time signing secret |
| `installation.unsubscribe(id)` | DELETE `/webhooks/{id}` | `events.manage` | `{ deleted: 1 }` |
| `installation.deliveries()` | GET `/deliveries` | `events.manage` | Newest 50 delivery records |
| `installation.attempts(id)` | GET `/deliveries/{id}/attempts` | `events.manage` | Up to three attempts for the delivery ID in chronological order |
| `installation.extensions()` | GET `/extensions` | `extensions.read` | Extensions visible under the grant |
| `installation.createExtension({ point, label, path })` | POST `/extensions` | `extensions.read`, `extensions.write` and the extension point scope | Registered extension |
| `installation.deleteExtension(id)` | DELETE `/extensions/{id}` | `extensions.read`, `extensions.write` and the extension point scope | `{ deleted: 1 }` |
| `installation.redeem(ticket)` | POST `/launches` | `extensions.read` and the extension point scope | Extension point and installation coordinates |

Installation suffixes are relative to `/api/platform/{api_version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}`. The SDK gets the version and coordinates from the grant. See the [OpenAPI contract](../../specs/032-developer-platform/contracts/openapi.json) and [webhook delivery contract](events.md).

## Run the example

The demo requires Node.js 22 or later and a loopback Kit with the optional developer-platform feature. Register an exact IPv4 loopback development redirect URI on an unused port and enable development loopback webhook delivery for the chosen destination. Create a release with `actions.invoke events.manage events.read installation.read`. Supply its synthetic client ID, secret, release ID and branch ID through the environment. Use an eligible organization member's browser session for consent.

| Environment variable | Value |
| --- | --- |
| PLATFORM_ORIGIN | Kit origin, for example `http://127.0.0.1:8123` |
| DEMO_PORT | The reserved demo port from the registered redirect URI |
| CLIENT_ID, CLIENT_SECRET | Synthetic confidential development client credentials |
| RELEASE_ID, BRANCH_ID | Positive numeric IDs from the local Kit |

Run `node examples/external-app/demo.mjs` from the repository root. Open the printed install URL. Once connected, enter `read`, `actions`, `subscribe`, then `note Hello from the external app`. If the returned action is pending, approve it in the Kit as an authorized member. Use `action <id>`, `deliveries` and `stats` to inspect the outcome. Enter `revoke` followed by `read` to exercise the revoked grant. Enter `quit` to close the listener. Each run keeps one installation in process memory.

## Use the SDK from another Node app

Import `DeveloperClient`, `PlatformError` and `verifyWebhook` from `developer-sdk/index.mjs`. TypeScript resolves `index.d.mts` automatically. The SDK uses Node built-ins and defaults to IPv4 loopback for the platform, OAuth callback and webhook receiver. Keep the confidential client and authorization flow in the application's server process.

```js
const client = new DeveloperClient({ platformOrigin, clientId, clientSecret, redirectUri });
const flow = client.beginAuthorization({ releaseId, branchId, scope: 'installation.read' });
```

Associate `flow` with the initiating browser session and redirect that browser to `flow.url`. In the registered callback handler, retrieve the original flow and exchange the full callback URL. Each matching flow expires after five minutes and can be used once.

```js
const grant = await flow.exchange(callbackUrl);
const installation = client.installation(grant);
const details = await installation.read();
await client.revoke(grant.access_token);
```

Use the same `idempotencyKey` when retrying a particular `installation.invoke(action, input, idempotencyKey)` call. HTTP failures throw `PlatformError` with a numeric `status`. A timeout or transport failure rejects the call and leaves its server outcome unknown.

For a reusable server-side app, set `allowHttps: true` on the client with a fixed HTTPS `platformOrigin` and the exact registered HTTPS `redirectUri` from trusted configuration. In this mode, new webhook destinations also require HTTPS. The platform origin can contain a port and has no path, query or fragment. A registered callback can include fixed query parameters. The names `code`, `state` and `error` are reserved for the response. SDK requests reject redirects.

Resource IDs are positive JavaScript safe integers. Authorization accepts up to 32 unique space-separated scope names totaling at most 1,024 UTF-8 bytes. Action names are limited to 80 characters, proposal input to 8,192 serialized UTF-8 bytes and idempotency keys to 100 UTF-8 bytes. The host validates each action's schema. The built-in `installation.note` takes a nonblank `text` of up to 500 UTF-8 bytes. Webhook topics are limited to 128 characters and callback and webhook URLs to 2,048 bytes. Extension points and labels allow up to 80 characters. Extension paths allow up to 256 characters and start with one slash, using ASCII letters, digits, slashes, dots, hyphens and underscores. Two consecutive dots are reserved. Redeem a 64-character launch ticket on the app server with the matching installation grant. The Kit issues tickets for a single use within 60 seconds.

## Webhook receiver

The delivery includes `X-Kit-Event-Id` and `X-Kit-Signature: t=<unix>,v1=<hex>`. The SDK compares HMAC-SHA256 over the ASCII timestamp, a period and the exact request body bytes against the received digest using a timing-safe comparison. It accepts at most five minutes of clock skew. Pass the raw body to `verifyWebhook(rawBody, signatureHeader, subscriptionSecret)` before parsing JSON. The demo keeps the subscription secret in memory, accepts each event once, and records a receipt only after successful processing. Its 10,000 in-memory receipt limit is intended for one local test run. A long-running receiver needs durable receipts committed with its business changes.

## Verification boundary

Run `node --test developer-sdk/*.test.mjs` from the repository root. The SDK tests use loopback sockets and synthetic responses to check the v1 and v2 installation routes, OAuth and PKCE, webhook signatures, retries, duplicates and revocation. HTTPS configuration and callback matching use simulated transport. For the Kit consent, queue and persistence checks, see the [local integration runbook](e2e.md).

## Local application generator

From the parent directory of a new project, run node /path/to/kit/developer-sdk/create.mjs my-app. The project is standalone and includes the SDK, declarations, license and interactive loopback receiver. Use Node 22 or later. It refuses existing destinations. Configure the six environment variables in its README and use npm start. Do not use the in-memory example in production.
