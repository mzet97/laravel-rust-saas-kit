# Threat Model (STRIDE) — living document, detailed at M5

- **Spoofing:** session fixation, credential stuffing → native auth, throttled login, session regeneration on login, Secure/HttpOnly/SameSite cookies, CSRF protection.
- **Tampering:** webhook forgery/replay, mass assignment → signed webhooks + timestamp + idempotency keys, fill structs (`#[laravel::input(fills = …)]`), typed validation.
- **Repudiation:** sensitive actions without trail → append-only audit logs (actor, tenant, action, resource, correlation ID, outcome; never secrets).
- **Information Disclosure:** IDOR / cross-tenant access / error leakage → tenant-scoped queries, policies, 404-over-403, redacted logs, hashed API keys (full value shown once).
- **Denial of Service:** brute force, quota exhaustion → rate limiting per user/org/IP, concurrent-safe usage metering, upload size/type validation.
- **Elevation of Privilege:** role escalation, SSRF via webhook targets → backend RBAC enforcement, SSRF denylist (loopback, link-local, metadata endpoints, unsafe redirects), path-traversal-safe storage keys.

Controls map to OWASP categories (SQLi via bound typed queries, XSS via Inertia escaping + CSP/security headers, insecure deserialization avoided). LGPD/GDPR: technical controls documented; no automatic legal-compliance claim.
