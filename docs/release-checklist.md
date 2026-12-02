# Release Checklist (SPEC-029) — executed 2026-12-02

Every item links to evidence produced in this cycle. Anything without
evidence stays unchecked and blocks a Production Ready claim.

## Code & Tests
- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` (both editions)
- [x] `cargo test --locked` — 80 tests (Pro), `cargo test --no-default-features` — 15 tests (Community)
- [x] `npm run types:check`, `npm run check`, `npm run build`
- [x] Playwright E2E (2 flows: public pages; register → dashboard → project) — `npm run test:e2e`
- [x] CI covers Rust, frontend, both editions and E2E (`.github/workflows/ci.yml`)

## Security
- [x] Cross-tenant isolation suites (API, lists, members, files, search, channels, notifications)
- [x] Security headers (CSP, Referrer-Policy, Permissions-Policy + framework frame/nosniff)
- [x] `cargo audit` — 0 vulnerabilities (1 allowed yanked-crate warning, transitive)
- [x] `npm audit --omit=dev` — 0 vulnerabilities (unused vgpu deps removed)
- [x] Secret scan on the Community candidate (generator gate)
- [ ] Full chaos suite (worker interruption, Redis/DB transient failure) — SPEC-025 remainder
- [ ] Independent penetration review — external, owner decision

## Data & Operations
- [x] Backup/restore drill executed (pg_dump 60K → scratch DB, 27 tables, verified, dropped)
- [x] Migrations forward-only, applied locally (17 migrations)
- [x] k6 benchmarks: debug + release reports in `benchmarks/results/` (light endpoints only)
- [x] SBOM generator (CycloneDX, 729 components) — `scripts/generate-sbom.py`

## Distribution
- [x] Community/Pro separation (Cargo `pro` feature), both editions tested in CI
- [x] Generator candidate + leak scan green
- [ ] Physical packaging + license files per edition (SPEC-027 T-004)
- [ ] Stripe sandbox validation (checkout, webhooks, reconciliation) — needs owner credentials
- [ ] External publication — owner authorization required

## Verdict
NOT Production Ready yet: chaos suite, Stripe sandbox validation,
physical packaging and publication remain open. Everything checked
above is reproducible from the linked commands.
