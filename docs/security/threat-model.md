# Threat Model (STRIDE) — living document, detailed at M5

- **Spoofing:** session fixation, credential stuffing → password validation, session regeneration before MFA pending state and again on login, mandatory TOTP for interactive sessions, one-time recovery codes, per-IP and per-account throttles, Secure/HttpOnly/SameSite cookies, CSRF protection.
- **Tampering:** webhook forgery/replay, mass assignment → signed webhooks + timestamp + idempotency keys, HTTPS-only outbound destinations with pinned DNS answers, fill structs (`#[laravel::input(fills = …)]`), typed validation.
- **Repudiation:** sensitive actions without trail → audit logs for auth and domain events (actor, tenant, action, resource; never secrets), retained for 365 days.
- **Information Disclosure:** IDOR / cross-tenant access / error leakage → tenant-scoped queries, policies, 404-over-403, redacted logs, hashed API keys (full value shown once).
- **Denial of Service:** brute force, quota exhaustion → rate limiting per user/org/IP, concurrent-safe usage metering, upload size/type validation.
- **Elevation of Privilege:** role escalation, SSRF via webhook targets → backend RBAC enforcement, SSRF denylist (loopback, link-local, metadata endpoints, unsafe redirects), path-traversal-safe storage keys.

Controls map to OWASP categories (SQLi via bound typed queries, XSS via Inertia escaping + CSP/security headers, insecure deserialization avoided). LGPD/GDPR: technical controls documented; no automatic legal-compliance claim.

## Per-Module STRIDE (expanded)

| Module | Main threats | Controls in place today | Residual / planned |
|---|---|---|---|
| Identity (003) | Spoofing (credential stuffing, fixation), enumeration | TOTP required before session login, encrypted TOTP secrets, one-time hashed recovery codes, replay-resistant TOTP counter, per-IP/account throttles, `session.regenerate()` before MFA and on completion, generic credential errors, non-privileged prod-guarded demo seeder | Session-device revocation UI and account recovery process |
| Tenancy/Orgs (004/006) | Information disclosure (IDOR), cross-tenant write fallback, elevation via role edits | Membership-resolved `TenantContext`, fail-closed `from_session_for_write` (403 on revoked membership), strict `for_api_request` (`ApiKey::organization_id` binding), 404-hiding, transactional last-owner invariant & atomic ownership transfer, transactional invitation acceptance returning persisted role | Slug routing + RLS evaluation |
| Authorization (005) | Elevation of privilege | Typed `Role`/`Permission` matrix (`src/support/authorization.rs`, fail-closed) enforced on all web and API mutations, demoted-viewer deletion blocked, strict platform/org separation | Custom roles, per-resource policies |
| Billing (007/008/009) | Tampering (state forgery), webhook retry loss, quota races | Explicit state machine, provider boundary, fake forbidden in prod (API & web), transactional Stripe webhook deduplication/retry (`lock_for_update` + `processed_at IS NULL` reprocess + `metadata[plan_slug]` reconciliation), atomic idempotent metering + audit | Asaas incoming webhook handler with live keys |
| API & Webhooks (017/018) | Spoofing (stolen tokens), SSRF, secret leakage | SHA-256 token hashes bound to `organization_id`, HTTPS-only DNS-pinned webhooks with redirects disabled, `APP_KEY`-encrypted signing secrets, `Cache-Control: no-store` on secret-issuing views, `TRUSTED_PROXIES` env config | Key rotation UI, rate-limit headers |
| Admin/Audit (015/016) | Elevation, DoS on aggregates, repudiation gaps | Global `is_platform_admin` flag gate (404), SQL `GROUP BY` aggregates, audit events for auth and domain changes, 365-day retention | Per-tenant audit UI/export, tamper-evidence |
| Jobs/Workflows (012/013) | Tampering via replay, stuck runs | Idempotent steps/jobs, unique workflow starts, persisted state, worker SIGKILL recovery verified | Outbox (ADR-012) |
| Storage/Search/AI/Realtime (014/019/020/023) | Disclosure via paths/snippets/channels, quota races, credential wipe | Private-by-default files with path-traversal validation, transactional SQL `SUM(size_bytes)` quota + orphan cleanup, tenant- & RBAC-filtered web/API search, BYOK key encrypted & preserved on partial updates, MFA-gated private channels | Full-text search index, upstream AI token streaming |
| Distribution (027) | Secret leakage, supply-chain tampering | 100% MIT open source (`ADR-014`), full Git-history secret scan (`Gitleaks`), dual-profile (`--no-default-features` & Full) CI, `cargo-audit`/`cargo-deny`/OSV/Trivy/Semgrep, CycloneDX SBOMs, keyless Cosign signatures | Automated release tagging on GitHub Releases |

Webhook destinations are validated when configured and again when delivered. Delivery resolves all DNS answers, rejects the destination if any answer is private, loopback, link-local, unique-local, or otherwise restricted, pins the accepted answers in the HTTP transport, and disables redirects. Tests cover restricted address families, mixed public/private DNS answers, redirect rejection, signature material, and delivery behavior.

The installed request middleware caps in-memory request bodies at 2 MiB and streamed multipart forms at 16 MiB before handlers run. Multipart files are first spooled to temporary files. The file handler now checks the measured upload size against the tenant's remaining storage quota before loading its bytes into memory.

The repository CI workflow contains the current detailed security gate inventory. Release and production deploy call that workflow as a required dependency; production deploy additionally scans the built image before pushing it. GitHub environment reviewers and required status checks remain repository settings and must be enabled by an owner before production use.

Method: STRIDE per category (Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege), reviewed at each release gate (SPEC-025/029). No control is claimed before it exists in code and tests.
