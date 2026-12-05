# Changelog

All notable changes are documented here (Keep a Changelog format). Versions follow the kit's release policy; upgrade guides accompany breaking changes.

## [Unreleased]

### Changed
- **License (ADR-014, PR `#26`):** Migrated the entire repository to the standard OSI-approved **MIT License** (`LICENSE`, `Cargo.toml`, `package.json`, `THIRD_PARTY_NOTICES.md`). Removed all fair-code / 1% revenue donation clauses, Gumroad configuration (`GUMROAD_PRODUCT_URL`), and legacy license files (`COMMERCIAL-LICENSE-FAQ.md`, `LICENSE-COMMUNITY`, `LICENSE-PRO-DRAFT`, `docs/commercial/gumroad-product.md`). Retained Cargo's `pro` feature strictly as a technical composition switch (`--no-default-features` minimal build vs default full build, both 100% MIT).
- **Security & Multi-Tenancy Hardening (PR `#26`):**
  - Hardened `database/seeders/mod.rs`: `demo@example.com` never receives `is_platform_admin = true`, guarded by `APP_ENV != production || DEMO_MODE=true`, and idempotent on re-runs.
  - Added fail-closed `TenantContext::from_session_for_write` (403 on revoked membership, no silent fallback) and `TenantContext::for_api_request` (strict `ApiKey::organization_id` binding) across `projects`, `files`, `api_keys`, `webhooks`, `billing`, `ai`, and `search` (plus dedicated `search::web_search`).
  - Added typed `Role` / `Permission` RBAC module (`src/support/authorization.rs`), closed demoted-viewer deletion bypass in `projects::destroy`, enforced `Permission::BillingManage` and `FakePaymentProvider::ensure_allowed` on web billing routes, and added `Cache-Control: no-store` + audit logging on secret-issuing web routes.
  - Wrapped Stripe webhook deduplication/sync in `db::transaction_with_attempts(3)` + `lock_for_update()` so unprocessed rows (`processed_at IS NULL`) safely retry, and propagated/reconciled `metadata[plan_slug]` across Checkout and webhooks.
  - Serialized `projects::store`, `files::{api_store,web_store}` (SQL `SUM(size_bytes)` + orphan storage cleanup + path-traversal filename validation), `members::{change_role,remove,transfer_ownership}`, and `invitations::accept` (returning persisted membership role for existing members) inside transactions with row locks.
  - Made `TRUSTED_PROXIES` configurable via env, removed no-op `example_middleware`, preserved custom `Referrer-Policy`/security headers, added `session.regenerate()` after MFA completion, preserved encrypted BYOK AI keys on partial config updates (`clear_api_key: true` to clear), parallelized `dashboard::show` checklist counts with `tokio::try_join!`, aggregated `admin::metrics` via SQL `GROUP BY`, and aligned `Dockerfile` storage ownership (`--chown=65532:65532`) with `USER 65532:65532`.

### Added
- Security hardening (PR `#24`): mandatory TOTP MFA (encrypted secrets, atomic replay counter, hashed one-time recovery codes, per-IP/account throttles), DNS-pinned HTTPS-only outbound webhooks with redirects disabled, `APP_KEY`-encrypted webhook signing secrets (migration `000022`), SHA-256 minimized incoming Stripe webhook storage (migration `000023`), mandatory MFA schema (migration `000024`), Chainguard distroless runtime image, keyless Cosign image signing, CycloneDX SBOMs, and automated security workflow (`Gitleaks`, `cargo-audit`, `cargo-deny`, `OSV-Scanner`, `npm audit`, `Semgrep`, `Trivy`, `actionlint`, `zizmor`).
- Regression suite `tests/review_hardening.rs` (8 tests) bringing total coverage to **120 Full / 30 Minimal Rust tests** across 37 suites + 3 Playwright E2E smoke specs.
- Identity: native e-mail verification (signed links, notice/resend), anti-enumeration password reset, profile and password change.
- Multi-tenancy: organizations, hashed expiring invitations, member management with last-owner invariant and ownership transfer, session organization switching.
- Billing domain: persisted subscriptions with an explicit state machine, per-plan entitlements and atomic, idempotent per-tenant usage metering; Stripe Checkout/Portal/Webhooks and optional Asaas Pix behind the provider boundary.
- Durable workflows: onboarding, trial lifecycle, data export and organization deletion (7-day grace), all on the native engine.
- Queues: scheduled invitation pruning, audit pruning, and orphan-file cleanup jobs with retry policies; failed-job inspection for platform admins.
- Storage: private tenant files with signed 5-minute downloads and plan byte limits; audit trail and platform admin with per-user feature-flag management.
- Public API: revocable scoped API keys, signed outgoing webhooks (SSRF-validated), tenant-filtered search, in-app notifications, optional AI gateway with pre-call token metering.
- Realtime: private organization/user channels authorized by membership and MFA verification.
- Capability showcase (`/features`, `/api/capabilities`) and Next.js-style docs system (`/docs/{slug}`) generated from one honest catalog.
- Observability: OpenTelemetry feature enabled; deep readiness on stateless routes degrading to 503 JSON when the database is down.
- SDD foundation: 30 specs with plans/tasks/acceptance/verification, 14 ADRs, formal data model, OpenAPI contract, structural audit script.
- Official Laravel Rust `0.1.4` skeleton foundation (Laravel CLI `0.3.0`) renamed to `laravel-rust-saas-kit`, `saas-kit` CLI (`setup`, `doctor`, `make:module`), Docker Compose local stack, and Google Cloud Run deployment guide & workflow.
