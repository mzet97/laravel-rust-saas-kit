# Project Status

- **Updated:** 2026-12-05
- **License:** 100% Open Source — OSI-approved **MIT License** ([ADR-014](docs/decisions/adr-014-mit-open-source-license.md), PR `#26`)
- **Framework:** Laravel CLI `0.3.0`, `laravel-rust 0.1.4`, Rust `1.99+`, Node `24.x`, PostgreSQL `17`
- **Build profiles:** Full (`default = ["pro"]`) and Minimal (`--no-default-features`) — both 100% MIT and CI-verified on every PR/push.

## Shipped & Verified Milestones

- **SDD & Architecture:** 30 specs in `specs/`, 4 templates, 14 ADRs (`docs/decisions/README.md`), formal data model (`docs/architecture/data-model.md`), OpenAPI contract, and 100% traceability matrix (`scripts/check-sdd.sh` passes).
- **Auth & Mandatory MFA (`SPEC-003`, PR `#24`):** registration, login, e-mail verification (signed links), anti-enumeration password reset, profile/password management, mandatory TOTP enrollment & challenge, encrypted TOTP secrets, atomic replay counter, hashed one-time recovery codes, per-IP/account throttles, and `session.regenerate()` after MFA completion.
- **Multi-Tenancy, Organizations & Typed RBAC (`SPEC-004`–`006`, PR `#26`):** organizations, hashed expiring invitations (transactional `accept` returning the persisted membership role), member management with transactional last-owner invariant and atomic ownership transfer, session organization switching with fail-closed writes (`TenantContext::from_session_for_write`), scoped API keys bound strictly to `organization_id` (`TenantContext::for_api_request`), and typed `Role`/`Permission` authorization (`src/support/authorization.rs`).
- **Billing, Plans & Metering (`SPEC-007`–`009`, PR `#26`):** persisted subscriptions with explicit state machine, Stripe hosted Checkout + Customer Portal + atomic transactional webhook deduplication/retry (`processed_at IS NULL` reprocessed, `metadata[plan_slug]` reconciled), Asaas Pix adapter (Brazil), per-plan entitlements, atomic idempotent metering, and RBAC + production fake-provider guard on both API and web routes.
- **Workflows, Queues, Storage, API, Webhooks, Notifications, Search, AI, Admin (`SPEC-010`–`023`):** durable onboarding/trial/export/deletion workflows, scheduled pruning jobs, private tenant files with SQL-aggregated byte quota enforcement + orphan cleanup + path validation, HTTPS-only DNS-pinned SSRF-safe webhooks with `APP_KEY`-encrypted secrets, tenant-filtered web & API search, in-app notifications, BYOK AI gateway (preserving encrypted key on partial config updates, `clear_api_key: true` to clear), and platform admin console with SQL `GROUP BY` metrics + 365-day audit trail.
- **Security, Packaging & Cloud Run (`SPEC-025`–`030`, PR `#24` & PR `#26`):** `TRUSTED_PROXIES` env support, non-overwriting security headers, non-privileged prod-guarded demo seeder (`is_platform_admin: false`), zero-high/critical CVE Chainguard runtime image (`USER 65532:65532`, `--chown=65532:65532`), keyless Cosign image signing & SBOM attestations, backup/restore drill, chaos drills (DB outage, Redis outage, worker SIGKILL), and k6 benchmarks.
- **MIT 100% Open Source Migration (`ADR-014`, PR `#26`):** replaced fair-code/donation clause and Gumroad paths with standard OSI-approved MIT License across `LICENSE`, `Cargo.toml`, `package.json`, `README.md`, landing/features/docs, `release.yml`, and `scripts/check-licensing.sh`.

## Latest Verified Test & CI Results (2026-12-05, `main` after PR `#26`)

| Gate | Command / Workflow | Result |
|---|---|---|
| Rust format | `cargo fmt --check` | Pass |
| Rust lint (Full & Minimal) | `cargo clippy --all-targets --locked -- -D warnings` (both profiles) | 0 errors |
| Rust tests (Full) | `cargo test --locked` | **120 passed, 0 failed** (37 suites, incl. 8 tests in `tests/review_hardening.rs`) |
| Rust tests (Minimal) | `cargo test --no-default-features --locked` | **30 passed, 0 failed** (37 suites) |
| Migrations | 25 forward-only migrations (`000000`–`000024`) on fresh PostgreSQL 17 | **25/25 applied cleanly** |
| Licensing audit | `sh scripts/check-licensing.sh` | Pass (100% MIT) |
| Rustdoc audit | `sh scripts/check-docs.sh` | Pass (123 files documented in both profiles) |
| Security & release gates | `python3 scripts/check-security-exceptions.py`, `sh tests/release_tag.sh` | Pass |
| Frontend | `npm run types:check && npm run check && npm run build` | Pass |
| Playwright E2E | `npx playwright test e2e/smoke.spec.ts` | **3/3 passed** |
| GitHub Actions (`CI` + `Security`) | 7 required checks (`Rust`, `Frontend`, `E2E`, `Secret scan`, `Dependency advisories`, `Source/config/workflow scans`, `SBOM`) | **7/7 successful** |

## Pending / Next Priorities

- Asaas incoming webhook verification and reconciliation with live sandbox/production credentials.
- Revenue analytics (MRR/churn) once live payment history is collected.
- Additional `saas-kit` CLI generators (`new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade`) as framework APIs stabilize toward `laravel-rust 1.0`.

## Risks

- `laravel-rust` is currently `0.1.4` (pre-1.0); mitigated by Cargo lockfile pinning, dual-profile CI, and compile-time regression tests.
