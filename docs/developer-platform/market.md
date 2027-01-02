# App review, marketplace and local billing

These session-authenticated web endpoints return JSON. Use the normal web CSRF token for writes. Route IDs are positive integers. Success is HTTP 200. A hidden or cross-organization resource returns 404, an invalid transition or stale quote returns 409, and malformed input returns 422.

| Method and path | Request | Response |
| --- | --- | --- |
| POST /developer/releases/{release_id}/submission | Empty | `{"release_id":1,"status":"submitted"}` |
| GET /developer/reviews?after=0 | Independent platform administrator, optional numeric release ID cursor | `{"reviews":[{"app_id":1,"name":"Example","release_id":1,"version":1,"description":"...","scopes":"installation.read","api_version":"v1","price_minor":1000,"currency":"USD"}],"next_after":null}` |
| POST /developer/releases/{release_id}/review | `{"decision":"approve"}` or `{"decision":"reject"}` | `{"release_id":1,"status":"approved"}` or `rejected` |
| POST /developer/apps/{app_id}/suspension | `{"status":"suspended"}` or `{"status":"active"}` | `{"app_id":1,"status":"suspended"}` or `active` |
| GET /developer/marketplace?after=0 | Signed-in user, optional numeric app ID cursor and literal case-insensitive q (up to 100 characters in name or description) | `{"apps":[{"app_id":1,"name":"Example","release_id":1,"version":1,"description":"...","scopes":"installation.read","api_version":"v1","price_minor":1000,"currency":"USD","client_id":"..."}],"next_after":null}` |
| POST /developer/installations/{installation_id}/billing-approval | `{"release_id":1,"generation":1,"price_minor":1000,"currency":"USD"}` | `{"entitlement_id":1,"installation_id":1,"release_id":1,"generation":1,"price_minor":1000,"currency":"USD","developer_minor":900,"platform_minor":100}` |

Review applies only to active public apps. The publisher submits a draft. A platform administrator outside the developer organization reviews it. The registry publishes the approved release separately. Discovery shows the highest released version per active public app with a production client. Both lists return up to 50 records per page.

Suspending invalidates client secrets and existing installation generations. Reinstatement requires fresh client credentials and installation consent. A tenant billing manager explicitly approves the exact paid production release, generation and quoted amount after installation. The unique installation ID and generation identify one approval. Retrying it returns the same ledger entry. A new generation requires fresh approval. Free and development grants do not need a billing approval.

The ledger records an authorization only. The local example allocates 10% of gross minor units to the platform, rounded down, and the rest to the developer. It moves no money and establishes no payout obligation.

Integration mounts `crate::http::handlers::developer::market::web(route)`, registers `database/migrations/developer/0001_01_01_000033_create_app_market.rs` after 000030 and exposes `crate::models::app_market`. The grant resolver calls `crate::actions::developer::market::entitled(&installation, &release)` after validating the installation, client, app and release.

Suspension stores an empty secret hash on all clients. The registry must rotate to a fresh digest after reinstatement. OAuth must accept only a digest match against a nonempty stored hash, bind outstanding codes to the client and installation generations, and serialize install/rotation against the app row so suspension wins over concurrent writes.

Local coverage is in `tests/dp_market.rs`. Use a disposable PostgreSQL database and run `cargo test --locked --features developer-platform --test dp_market --test dp_runtime`. The runtime suite follows an independent tenant through installation, billing approval, re-consent and suspension.

## Publisher handoff and allocation

Search applies to the latest reviewed release before pagination. A production listing offers install_url on the registered HTTPS callback origin at /install. The publisher must implement this entry point and initiate OAuth with its own state and verifier. No callback parameters, credentials or tenant data are forwarded. Opening a listing never grants access.

Call Capabilities::platform_share_bps before installing the host registry to override the sample allocation. Use 0 through 10000 basis points. The platform portion rounds down and the developer receives the remainder. Prior approvals retain their original amounts. No provider is charged.

## Direct installation

An active verified organization manager selects a branch in Marketplace and confirms the release, all declared scopes and the price. Cancel sends no request. The session and CSRF protected POST /developer/marketplace/installations accepts organization_id, branch_id, client_id, release_id, version, api_version, name, scopes, price_minor, currency, generation and decision ("approve"). Generation is zero for a new target or the current generation for a replacement. A stale decision fails with 409. Reload before reviewing again.

The response contains installation_id, branch_id, release_id, generation and status. This creates an audited installation without any callback, authorization code, token or payment. Replacing a grant invalidates its prior access and billing approval. The separate publisher OAuth flow remains required to issue API credentials. It reauthorizes the installation, so complete that step before approving paid access. Do not treat a marketplace click as a payment or proof of client identity.
## Optional payment provider integration

Register `Capabilities::require_settlement` before freezing the host registry to require a paid production approval to match a confirmed local payment. With no policy configured, explicit local approval is sufficient. Development installations and free releases skip this lookup. The existing platform_share_bps allocation remains independent from the provider.

Use a read-only local lookup keyed by approval ID and the installation, generation, release, tenant, branch, publisher, currency and gross amount. Check the stored split rather than recomputing it at current rates. Return false for a mismatch, missing confirmation or reversed payment. Errors propagate without granting access. Use the host's separate checkout and verified provider notifications to maintain this state. Never initiate a charge from the lookup. The policy can run several times per operation.

The dp_market test supplies a synthetic settlement policy. The runtime suite covers the local approval default. No provider, real charge, transfer or refund is included.
