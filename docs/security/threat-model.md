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
| Identity (003) | Spoofing (credential stuffing, fixation), enumeration | TOTP required before session login, encrypted TOTP secrets, one-time hashed recovery codes, replay-resistant TOTP counter, per-IP/account throttles, session regeneration, generic credential errors | Session-device revocation UI and account recovery process |
| Tenancy/Orgs (004/006) | Information disclosure (IDOR), elevation via role edits | Membership-resolved context, 404-hiding, last-owner invariant, hashed expiring invitations | Slug routing + RLS evaluation |
| Authorization (005) | Elevation of privilege | Backend permission matrix on every mutation, platform/org separation | Custom roles, per-resource policies |
| Billing (007/008/009) | Tampering (state forgery), repudiation, quota races | Explicit state machine, provider boundary, fake forbidden in prod, idempotent metering + audit | Atomic quota hardening, reconciliation (SPEC-018/025) |
| API (017) | Spoofing (stolen tokens), DoS | SHA-256 token hashes, guard on all v1 routes, consistent errors | Key scopes/rotation, rate-limit headers |
| Admin/Audit (015/016) | Elevation, repudiation gaps | Global flag gate (404), audit events for authentication and domain changes, 365-day retention | Per-tenant audit UI/export, tamper-evidence |
| Jobs/Workflows (012/013) | Tampering via replay, stuck runs | Idempotent steps/jobs, unique workflow starts, persisted state | Outbox (ADR-012), interruption chaos tests |
| Storage/Search/Realtime (014/019/020) | Disclosure via paths/snippets/channels | Specified controls before implementation (private-by-default, filtered search, private channels) | Implemented with their milestones |
| Distribution (027) | Disclosure of Pro source/secrets | Denylist generator + full Git-history secret scan, no git history in artifacts | Standalone-compile gate, GitHub branch protection enforcement |

Webhook destinations are validated when configured and again when delivered. Delivery resolves all DNS answers, rejects the destination if any answer is private, loopback, link-local, unique-local, or otherwise restricted, pins the accepted answers in the HTTP transport, and disables redirects. Tests cover restricted address families, mixed public/private DNS answers, redirect rejection, signature material, and delivery behavior.

The installed request middleware caps in-memory request bodies at 2 MiB and streamed multipart forms at 16 MiB before handlers run. Multipart files are first spooled to temporary files. The file handler now checks the measured upload size against the tenant's remaining storage quota before loading its bytes into memory.

The repository CI workflow contains the current detailed security gate inventory. Release and production deploy call that workflow as a required dependency; production deploy additionally scans the built image before pushing it. GitHub environment reviewers and required status checks remain repository settings and must be enabled by an owner before production use.

Method: STRIDE per category (Spoofing, Tampering, Repudiation, Information Disclosure, Denial of Service, Elevation of Privilege), reviewed at each release gate (SPEC-025/029). No control is claimed before it exists in code and tests.
