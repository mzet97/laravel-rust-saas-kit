# Installation API

Enable the optional `developer-platform` feature to expose the contract at `GET /api/platform/openapi.json`. The feature includes `pro`. The [OpenAPI 3.1 document](../../specs/032-developer-platform/contracts/openapi.json) uses full paths relative to the Kit origin.

## Authorize an installation

1. Generate a verifier, its S256 PKCE challenge and a fresh state value tied to the browser session. Open `GET /developer/authorize` with `response_type=code`, `client_id`, the exact registered `redirect_uri`, `release_id`, `branch_id`, space-separated `scope`, `state`, `code_challenge` and `code_challenge_method=S256`. The signed-in manager submits the consent handle and decision through the CSRF-protected page.
2. At the callback, verify the returned state. On denial the callback carries `error=access_denied`. On approval exchange the single-use code within five minutes at `POST /api/platform/oauth/token`. Send `grant_type=authorization_code`, `code`, `client_id`, `client_secret`, `redirect_uri` and `code_verifier` as JSON or form data from the app server.
3. The response contains `access_token`, `token_type`, `expires_in` (3600 seconds), `scope`, `organization_id`, `branch_id`, `installation_id` and `api_version`. Use these coordinates for every installation call. Send `Authorization: Bearer <access_token>` and JSON request bodies. Request fresh consent when moving to a release with additional scopes.
4. Call `POST /api/platform/oauth/revoke` with `client_id`, `client_secret` and `token` to retire a token. An authenticated revocation succeeds for an unknown token as well. Keep credentials, codes, signing secrets and tokens in the app server.

## Dashboard and integration test contract

Use `/api/platform/{version}/organizations/{organization_id}/branches/{branch_id}/installations/{installation_id}` as the base. Every success below returns HTTP 200. Braces in the table denote object fields.

| Method and suffix | Required scope | Request and response |
| --- | --- | --- |
| GET base | `installation.read` | Returns `{installation_id,organization_id,branch_id,api_version,scopes}`. Scopes are a string array. Version `v2` adds `app:{id,kind,environment}`. |
| GET `/actions` | `actions.invoke` | Returns `{actions,approval_required:true}` with authorized action names. |
| POST `/actions` | `actions.invoke` and the registered action scope | Send `{"action":"installation.note","input":{"text":"Hello"},"idempotency_key":"note-42"}`. Text is bounded to 500 UTF-8 bytes and the key to 1–100 UTF-8 bytes. Returns `{id,action,status,output}`. Retry the same proposal with its original key. |
| GET `/actions/{action_id}` | `actions.invoke` and the action scope | Returns the proposal with status `pending`, `denied` or `completed` and a nullable object output. A human approves execution. |
| GET `/extensions` | `extensions.read` | Returns an array of `{id,point,label,path,installation_id,generation}`. |
| POST `/extensions` | `extensions.write`, `extensions.read` and the point scope | Send `{"point":"installation.home","label":"App home","path":"/home"}`. Label length is 1–80 and the safe local absolute path length is 1–256. Returns the extension. |
| DELETE `/extensions/{id}` | `extensions.write`, `extensions.read` and the point scope | Returns `{deleted}`, a numeric count. |
| POST `/launches` | `extensions.read` and the point scope | Send `{ticket}` with the 64-character ticket. Returns `{point,organization_id,branch_id,installation_id}`. |
| POST `/webhooks` | `events.manage` and the topic's read scope | Send `{topic,url}`. Returns `{id,secret}` once. The built-in `action.completed` topic requires `events.read`. |
| GET `/webhooks` | `events.manage` | Returns active subscriptions as an array of `{id,topic,url}`. |
| DELETE `/webhooks/{id}` | `events.manage` | Returns `{deleted}` with the count. |
| GET `/deliveries` | `events.manage` | Returns the newest 50 delivery records with `id,subscription_id,event_id,topic,status,attempts,response_code,updated_at`. |
| GET `/deliveries/{id}/attempts` | `events.manage` | Returns up to three attempts in order with `attempt,status,response_code,created_at,updated_at`. |

A signed-in user's `GET /developer/extensions/{id}/launch` opens the app on a separate HTTPS origin in a sandboxed iframe. The app reads `#ticket=…` from the fragment and passes the ticket to its server for exchange. The ticket is valid for 60 seconds and one use, bound to that installation and client.

Webhook receivers verify `X-Kit-Signature` over the ASCII timestamp, a period and the exact body bytes with HMAC-SHA256. Compare the signed event ID and topic to `X-Kit-Event-Id` and `X-Kit-Event`, check freshness, and deduplicate by subscription, topic and event ID. Keep receipts separate for different installations even when they share a branch. A retry can arrive after successful processing if the sender missed the acknowledgement.

## Error handling

| Result | Meaning | App behavior |
| --- | --- | --- |
| OAuth callback with `error=access_denied` | The manager declined consent | Verify state and end the attempt. |
| 400 | Invalid OAuth request, client, code or grant type | Check the exact callback and verifier. Restart consent for an expired or used code. |
| 401 | Invalid, expired, revoked or currently ineligible access token | Check the installation, approval and billing state before requesting a fresh grant. |
| 403 | Required scope or permission missing | Check the granted scopes and seek consent for the required permission. |
| 404 | Resource outside this installation, unknown resource or API version mismatch | Rebuild the URL using the grant coordinates and version. |
| 409 | Conflict, including an existing webhook subscription for this topic | Inspect the existing resource before retrying. |
| 422 | Request validation failed | Correct the input before resubmitting. |
| 429 | Installation rate limit reached | Wait for the next fixed one-minute window. The default is 60 requests per installation per minute. |

Run `node --test developer-sdk/contract.test.mjs` from the repository root for offline contract checks. The tests inspect the descriptor. The [browser test](e2e.md) also fetches the mounted descriptor and compares attempt outcomes with the receiver. See the [external SDK and demo guide](sdk.md) for the full browser flow.
