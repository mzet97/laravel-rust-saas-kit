# OAuth client and consent contract

The web endpoints use the authenticated session, active organization and the Kit's CSRF protection. Send JSON with an `Accept: application/json` header for credential operations. The secret is visible only in the creation or rotation response.

| Method and path | Input | Success |
| --- | --- | --- |
| POST `/developer/clients` | `app_id` (integer), `environment` (`development` or `production`), `redirect_uri` | 201 JSON with `id` (numeric client record ID), `client_id`, `client_secret`, `environment`, `redirect_uri`, `generation` |
| POST `/developer/clients/{id}/rotate` | Empty body | 200, same fields as creation. Prior secret, codes and access tokens expire immediately. |
| POST `/developer/clients/{id}/revoke` | Empty body | 200 JSON `{"revoked":true}`. Invalidates outstanding codes and access tokens for this client. The current secret remains usable for fresh authorizations. |
| GET `/developer/authorize` | `response_type=code`, `client_id`, `redirect_uri`, `release_id`, `branch_id`, `scope` (space-separated), `state`, `code_challenge`, `code_challenge_method=S256` | Inertia page `Developer/Consent` |
| POST `/developer/authorize` | `consent_id` (opaque string from props), `decision` (`approve` or `deny`) | Redirect to the exact registered callback, appending `code` and `state` on approval, or `error=access_denied` and `state` on refusal. Inertia requests receive an external location response. |
| POST `/api/platform/oauth/token` | JSON or form body with `grant_type=authorization_code`, `code`, `client_id`, `client_secret`, `redirect_uri`, `code_verifier` | 200 JSON with `access_token`, `token_type="Bearer"`, `expires_in=3600`, `scope`, `organization_id`, `branch_id`, `installation_id`, `api_version` |
| POST `/api/platform/oauth/revoke` | JSON or form body with `client_id`, `client_secret`, `token` | 200 for an authenticated request, including an unknown token or one belonging to a different client. |

`Developer/Consent` props are flat. Numbers are `app_id`, `organization_id`, `branch_id`, `release_id`, `version`, and `price_minor`. Strings are `consent_id`, `app_name`, `organization_name`, `branch_name`, `environment`, `redirect_uri`, `api_version`, `currency`, and `kind`. `scopes` is a string array. Show both consent decisions and submit only the handle and chosen decision. Installed scopes and the release are bound server-side. Clients must compare the returned state with the initiating browser session before exchanging a code.

The authorization request requires a registered absolute HTTPS callback or an explicit `http://127.0.0.1` development callback. State is 1–256 visible ASCII characters. Codes expire after five minutes, consent handles after ten minutes, access tokens after one hour. Code verifiers use 43–128 RFC 7636 unreserved characters. Scope names are case sensitive. Bearer tokens travel in the Authorization header.

Integration registers migration `database/migrations/developer/0001_01_01_000031_create_app_oauth.rs` after the shared developer tables, declares `models::app_oauth`, `actions::developer::oauth` and `http::handlers::developer::oauth`. Mount the module's `web` function inside authenticated MFA web routes and its `api` function in the API router outside the Kit API-key guard. Protected platform routes call `actions::developer::oauth::authenticate(&request).await?`, then enforce the path binding, version and endpoint scope.

The server binds a ten-minute handle to the browser session, user, organization, rendered terms, client generation and installation generation. A later installation, upgrade, uninstall or client generation change requires a fresh preview. Exchanging a code checks the live installation and the approving member. A paid installation can receive its token before billing approval. Each resource request checks the current installation grant, including billing. Authenticated reuse of an exchanged code with its original verifier revokes the token issued by that code.

A malformed token or revocation request returns 400 JSON with `error`. Token exchange uses `invalid_request`, `invalid_client`, `invalid_grant` or `unsupported_grant_type`. Credential and token responses set `Cache-Control: no-store, private`.

The eight HTTP feature tests in `tests/dp_oauth.rs` target consent, stale approval, token exchange, expiry, replay revocation, rotation and tenant separation. Their execution requires the integrated routes and ephemeral test database.

Protocol references cover [OAuth security best practice](https://www.rfc-editor.org/rfc/rfc9700.html), [PKCE](https://www.rfc-editor.org/rfc/rfc7636.html) and [token revocation](https://www.rfc-editor.org/rfc/rfc7009.html).

## Renewal

POST to the same token endpoint with grant_type=refresh_token, client_id, client_secret and refresh_token. A successful exchange returns both credentials. Keep them on the server. A refresh replaces both and retains the approved scope, organization, branch, installation and API version. The refresh window closes 30 days after initial exchange. Grant changes require fresh consent. Revoking either current credential invalidates the pair. A stale refresh request fails. Never assume a lost response means a request failed.

Use client.managedInstallation(grant, { expiresAt, persist }) with an epoch millisecond deadline and a durable async save callback. It renews on demand within the last minute. Concurrent calls on the same instance share one renewal. Serialize rotation across processes using your installation store. A failed save leaves that instance blocked. Recover the stored grant or reauthorize before continuing. Business actions are never automatically replayed.
