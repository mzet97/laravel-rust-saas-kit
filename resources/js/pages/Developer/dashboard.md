# Developer dashboard integration

The shared Inertia boolean `developer_platform` is the current user's dashboard visibility for the active organization. It is false when disabled or when the verified manager check fails. The server rechecks membership and authority on every dashboard request. After an email or membership change, load a fresh page to refresh navigation.

Mount the authenticated session page `GET /developer` as `Developer/Index`. Its bootstrap contract is typed in `types.ts`. Supply the current organization's filtered records, including separately resolved installed releases, registered scope names and credential metadata. Keep hashes and cleartext secrets out of Inertia props. Credential creation and rotation return the fresh secret through a same-origin JSON response only.

Use the registry, OAuth and market contracts in `docs/developer-platform/{registry,oauth,market}.md` for the management writes and paginated discovery lists. Approve or deny a proposed action with `POST /developer/actions/{id}/decision`, JSON `{"decision":"approve"}` or `{"decision":"deny"}`. Return success as 2xx JSON. On success the dashboard reloads its Inertia props. Launch an authorized extension via full navigation to `GET /developer/extensions/{id}/launch`. The public schema link opens `GET /api/platform/openapi.json`.

External apps start OAuth with their own state and PKCE challenge. `GET /developer/authorize` renders `Developer/Consent` with the flat display props from the OAuth contract. The consent form posts only `consent_id` and `decision` to that endpoint and accepts the Inertia location response. For browser tests, select form inputs by label and submit buttons by their accessible name.

## Worker verification

The worker ran the project TypeScript check, scoped Vite+ format and lint, and a production frontend build with output in its isolated cache. Chromium exercised the built Inertia pages with intercepted loopback requests at 390px and 1440px. The smoke test checked exact draft, registration, suspension, billing and consent payloads, CSRF headers, action denial, cancellation of uninstall, a 422 response, marketplace and usage views, and callback navigation for both consent decisions. Rotation displayed a synthetic secret once, and dismissal removed it from the DOM. The check also inspected local storage, session storage and browser history state.

The coordinator owns route mounting, authenticated page props and full-stack browser tests. Billing terms use the separately supplied installed release even when the tenant has no publisher records. For dashboard tests, open **Installations** for grants, billing, action proposals, branches, sandboxes and extensions. Open **Marketplace** for the directory and administrator review. API counters and audit records are under **Activity**.
