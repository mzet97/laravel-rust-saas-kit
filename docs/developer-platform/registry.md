# Registry and installation contracts

All routes use the Kit web session, the active organization and CSRF protection. Send and accept JSON. Success returns HTTP 200. IDs are numeric. A write uses the authenticated user as actor. Authoring requires an enrolled developer with the organization's `ApiManage` permission. Tenant managers can create branches, install and uninstall apps without developer enrollment.

| Method | Path | Body | Response |
| --- | --- | --- | --- |
| POST | `/developer/accounts` | `{}` | DeveloperAccount for the current user and organization. Repeated enrollment returns the same row. |
| POST | `/developer/apps` | `{"name":"Sample","visibility":"private","kind":"service"}` | DeveloperApp. Visibility accepts `private` or `public`. Kind accepts `service` or `agent`. |
| POST | `/developer/apps/{app_id}/releases` | `{"version":1,"api_version":"v1","scopes":"installation.read","description":"First release","price_minor":0,"currency":"USD"}` | AppRelease in `draft`. Each version is a positive integer unique to this app. Terms and scopes are immutable. |
| POST | `/developer/apps/{app_id}/releases/{release_id}/publish` | `{}` | Released AppRelease. Private releases require draft status. Public releases require approval from marketplace review. |
| POST | `/developer/branches` | `{"name":"Main"}` | AppBranch in the active organization. Branch names are unique per organization. |
| POST | `/developer/sandboxes` | `{"name":"Sample sandbox"}` | AppSandbox with `organization_id` (new Kit tenant) and `developer_org_id` (its sponsor). Creator is an owner member of the new tenant. Switch the active organization using the Kit organization switch before adding its first branch. |
| DELETE | `/developer/installations/{installation_id}` | — | AppInstallation with `status:"uninstalled"`, cleared scopes and advanced generation. Repeated uninstall is idempotent. |
| GET | `/developer/branches` | — | Array of branches of the active organization. |
| GET | `/developer/sandboxes` | — | Array of sandboxes sponsored by the active developer organization. |
| GET | `/developer/installations` | — | Array of installations of the active organization, including uninstalled records. |
| GET | `/developer/apps` | — | Array of apps authored by the active developer organization. |
| GET | `/developer/apps/{app_id}/releases` | — | Array of releases of an app belonging to the active developer organization. |

Lists return up to 100 rows in descending ID order. Pass `?before=<last_id>` to continue. Cross-tenant resource IDs return 404. A role or missing developer enrollment returns 403. Invalid input returns 422 and a conflicting lifecycle transition or duplicate version/name returns 409.

## OAuth integration

Call `crate::actions::developer::registry::eligible(organization_id, &client, &release, branch_id)` for the consent screen. Call `install(organization_id, user_id, &client, &release, branch_id, scopes)` inside the OAuth transaction after explicit consent to the displayed organization, branch, client, release, price, currency and scopes. Both return `laravel::Result`. The latter returns AppInstallation. The branch must already exist in the installing organization. Developer enrollment applies to authors. Approval requires the installing tenant's current manager.

| Client environment | Eligible installation |
| --- | --- |
| Development | Draft or released version in a sandbox sponsored by this app's developer organization. |
| Production, private app | Released version in the app owner's own non-sandbox tenant. |
| Production, public app | Released version in a non-sandbox tenant. |

Release creation and publication never change a running installation. Every fresh grant, including an upgrade or reinstall, uses explicit OAuth consent. The requested scopes must be a subset of the selected release. A new generation replaces all prior permissions. Earlier release versions cannot replace later ones, including after uninstall. OAuth owns one-time consent and authorization-code consumption and must bind decisions to what the manager saw. Consume the decision in the same transaction as installation and code issuance. Access checks must compare the persisted generation and active status on every use.

The OAuth decision must be single-use and expire. Bind the challenge to the observed client generation and installation generation (or initial absence) so a consent screen opened before a rotation, uninstall or intervening consent cannot restore stale permissions. The registry serializes installation mutations on the installing organization row, then reloads the app, client, release and installation. The optional preflight variant `registry::consent_generation(organization_id, &client, &release, branch_id)` returns the observed generation or zero for a new installation. Store that value in the consent challenge. After `install` returns, require `observed_generation.checked_add(1) == Some(installation.generation)` before committing. A mismatch must roll back the transaction, including the installation and any signed-in decision or code writes.

Names allow up to 120 printable characters. The release description and scope input allow up to 1024 characters and 1024 bytes respectively. Scopes are stored in sorted order. Currency is a three-letter uppercase code. Only public releases can set a nonzero price.

`tests/dp_registry.rs` exercises registry routes, release immutability, publication gates, development/production isolation, fresh consent, installation generations and tenant roles. Run it against the integration checkout's isolated PostgreSQL setup with `cargo test --locked --features developer-platform --test dp_registry`. The pure distribution unit test in the action module checks 216 combinations of environment, release status, visibility and tenant.

The protected web group mounts the registry only when `developer-platform` is enabled. Release numbers and prices are limited to 9,007,199,254,740,991 to preserve exact JSON integers across the browser and SDK.
