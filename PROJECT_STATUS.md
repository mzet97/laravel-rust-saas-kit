# Project Status

- **Current milestone:** M2 — Pro Commercial Core (slices: tenancy, workflow demo, billing domain)
- **Framework:** Laravel CLI 0.3.0, `laravel-rust 0.1.4`, Rust 1.99.1, Node 24.15.0
- **Environment:** Docker via `distrobox-host-exec` (Docker 29.10.0, Compose v5.7.1); no AWS budget — local only.

## Completed
- SDD completion pass: 30/30 specs, 4 templates, plan/tasks/acceptance/verification for all 16 implemented specs, 12 expanded ADRs, formal data model, OpenAPI contract, 100% traceability matrix; `scripts/check-sdd.sh` passes.
- Installer inspected (cargo-dist, sha256-verified, installs to `~/.laravel/bin`, PATH untouched) and CLI installed.
- Official Rust skeleton generated, inspected, promoted to repo root; package renamed `laravel-rust-saas-kit`.
- Constitution, spec index, SPEC-000/001/002, capability matrix, threat model (summary), traceability created.
- First increment VERIFIED: Projects module + ownership test, health endpoints, API-token guard, commercial landing/pricing/Early Access, `saas-kit setup/doctor/make:module` (generator smoke-tested), Compose stack (Postgres/Redis healthy), 5 migrations applied locally.

## In Progress
- Commercial sales plan (approved 2026-12-03) executed locally: persisted design system (`design-system/laravel-rust-saas-kit/MASTER.md`, IBM Plex Sans + JetBrains Mono, slate/green tokens), rewritten sales landing (real workflow code, fair-code math table, honest benchmark scope), functional demo upgrades (seeded demo tenant, guided 5-minute dashboard tour, live Workflows page over `workflow_runs`, Ctrl+K command palette over tenant-filtered search), Gumroad purchase path (`GUMROAD_PRODUCT_URL` env-driven CTA + ready-to-paste listing copy in `docs/commercial/gumroad-product.md` + "Getting the Kit" docs topic), OG image from a real screenshot (`public/og.png`, `docs/screenshots/`).

## Pending / Next Priority
- Owner actions only: create the Gumroad product (account required), set `GUMROAD_PRODUCT_URL`, authorize external publication, rotate the exposed Stripe test secret, legal review of the draft license. Stripe sandbox checkout/webhooks already validated live; Asaas production keys and revenue analytics wait on real data.

## Tests Executed (2026-12-02, real results)
- `cargo test`: 42 passed (+ Next.js-style docs: /docs/{slug} topics with sidebar/TOC/pager, unknown slugs 404; live-verified after restart). Postgres/Redis via Compose on host; 12 migrations applied locally.
- `cargo fmt --check` pass; `cargo clippy --all-targets -- -D warnings` pass; `cargo check` pass.
- `npm run types:check` pass; `npm run check` pass (after `check:fix`); `npm run build` pass.
- Live smoke (detached local server): `GET /` 200, `GET /health/live` `{"status":"ok"}`, `GET /api/version` `{"laravel":"0.1.4"}`.
- `saas-kit doctor`: all critical checks passed (toolchain, APP_KEY, Postgres 127.0.0.1:5432, Redis 6379, storage writable).

## Blockers / Risks
- Laravel Rust 0.x beta: APIs may break; mitigated by version pin + compile proofs.
- MFA/API-keys/webhook-signing have no native 0.1.4 guide (see capability matrix).

## Technical Debt
- None yet.

## Demo Route Verification (live server)
- Guest: `/`, `/login`, `/register`, `/health/*`, `/api/version` -> 200; `/dashboard`, `/projects`, `/organizations`, `/admin*` -> 302 to `/login`.
- Authenticated (fresh registration): `/dashboard`, `/projects`, `/organizations` -> 200; `/admin` -> 404 for non-platform-admins (by design).
- Operational note: after any rebuild, restart the long-running local server (`./target/debug/laravel-rust-saas-kit`); a stale binary keeps serving old routes (root cause of the reported demo 404s, fixed by restart, no code change needed).

## Latest Increment
- SPEC-003 completed slice: native e-mail verification (signed links, resend, notice) and password reset (anti-enumeration), profile + password change. 48 tests passing; SPEC-003 T-003 VERIFIED, T-006 IN_PROGRESS (profile done).

- Workflows 2/4/5 live (trial conversion, data export to private file, org deletion with 7-day grace) and metering quota consumption is atomic under concurrency (57 tests).

- Backup/restore drill executed: pg_dump (60K) restored into a scratch database (27 public tables) and dropped. k6 local debug benchmark: 900 reqs, 0 failures, p95 8.38ms (benchmarks/results/2026-12-02-local-debug.md; release re-run required before claims).

- Community standalone achieved via Cargo feature separation: Pro build 78 tests, Community (--no-default-features) build 15 tests, both clippy-clean; CI now tests both editions.

- Chaos evidence: webhook retry recovery + metering rollback tests pass; live Redis stop/start drill kept the app healthy (database-backed drivers) and recovered.

- Chaos drills executed live: DB outage degraded readiness (503, stateless route after fix), Redis outage tolerated, queue worker SIGKILL mid-webhook-delivery recovered by redelivery after restart.

- Plan completion pass: Stripe implemented (live sandbox run awaits key location), AWS proven on LocalStack, notifications/realtime/AI/observability completed to available, i18n persisted (full string coverage remains). Catalog: 28 available, 3 in progress of 31. Early Access artifacts repackaged locally (unpublished).
