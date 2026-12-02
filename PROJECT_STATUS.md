# Project Status

- **Current milestone:** M2 — Pro Commercial Core (slices: tenancy, workflow demo, billing domain)
- **Framework:** Laravel CLI 0.3.0, `laravel-rust 0.1.4`, Rust 1.99.1, Node 24.15.0
- **Environment:** Docker via `distrobox-host-exec` (Docker 29.10.0, Compose v5.7.1); no AWS budget — local only.

## Completed
- Installer inspected (cargo-dist, sha256-verified, installs to `~/.laravel/bin`, PATH untouched) and CLI installed.
- Official Rust skeleton generated, inspected, promoted to repo root; package renamed `laravel-rust-saas-kit`.
- Constitution, spec index, SPEC-000/001/002, capability matrix, threat model (summary), traceability created.
- First increment VERIFIED: Projects module + ownership test, health endpoints, API-token guard, commercial landing/pricing/Early Access, `saas-kit setup/doctor/make:module` (generator smoke-tested), Compose stack (Postgres/Redis healthy), 5 migrations applied locally.

## In Progress
- M2 next slices: membership invitations, org switching in session, subscription persistence + Stripe sandbox checkout/webhooks (needs owner sandbox credentials), usage metering persistence, admin console. Early Access packaging prepared locally; external publication requires owner authorization.

## Pending / Next Priority
- M1 Community functional → M2 Pro core (tenancy, orgs, RBAC, Stripe sandbox, workflow demo) → security gates → Early Access distribution (external publication requires owner authorization).

## Tests Executed (2026-12-02, real results)
- `cargo test`: 20 passed (+ tenant-scoped API listing, viewer RBAC 403, Free-plan limit 422, membership-only organizations page). Postgres/Redis via Compose on host; 9 migrations applied locally. Audit trail records organization/project creation and project deletion.
- `cargo fmt --check` pass; `cargo clippy --all-targets -- -D warnings` pass; `cargo check` pass.
- `npm run types:check` pass; `npm run check` pass (after `check:fix`); `npm run build` pass.
- Live smoke (detached local server): `GET /` 200, `GET /health/live` `{"status":"ok"}`, `GET /api/version` `{"laravel":"0.1.4"}`.
- `saas-kit doctor`: all critical checks passed (toolchain, APP_KEY, Postgres 127.0.0.1:5432, Redis 6379, storage writable).

## Blockers / Risks
- Laravel Rust 0.x beta: APIs may break; mitigated by version pin + compile proofs.
- MFA/API-keys/webhook-signing have no native 0.1.4 guide (see capability matrix).

## Technical Debt
- None yet.
