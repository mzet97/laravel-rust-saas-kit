# Verification — SPEC-028

- **Date:** 2026-12-02 (full-suite run)
- **Commands:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` (42 passed, 20 suites), `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all gates green. saas-kit doctor exit 0; make:module smoke (Widget generated, build green after wiring, cleaned).
- **Residual gaps:** listed as PLANNED/BLOCKED tasks in `tasks.md`; nothing is marked VERIFIED without the evidence above.

## Laravel Rust 0.3.0 compatibility

- Preserve standalone boot, routes, authentication and tenant authorization with the released 0.3.0 framework.
- Register existing migrations with the 0.3.0 API while preserving their names and schema operations. Verify fresh and repeat migration behavior against PostgreSQL.
- Preserve Full and Minimal builds. Keep the security policy and PostgreSQL durability settings in place.

### Verification notes

The earlier combined qualification covered the standalone kit, an independent consumer, and an upgrade from populated 0.1.4 PostgreSQL data. The standalone upgrade branch keeps the dependency remediation as its base and carries the 0.3.0 compatibility changes in a separate commit.

Authenticated Projects benchmarks on the local development host showed inconsistent P99 ordering. PostgreSQL sampled WAL write and sync waits at transaction commit and session writes in both versions. Shared host load and a known local storage issue make these timings inconclusive for release performance. The findings identify database write stalls observed in QA. They cannot attribute the difference to the framework. Production performance is unqualified.

## Package composition on Laravel Rust 0.3.0

- AC-003: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked (128 passed), cargo test --locked --no-default-features (32 passed), npm run test:e2e (3 passed).
- AC-004: two host tests passed on PostgreSQL 18. Missing guard rejected at boot. Guest redirected, owner rendered Projects and wrote once, outsider denied host scope, viewer and outsider writes forbidden. The fixture tests server rendering with a minimal root template. It does not bundle React pages.
- AC-005: previous kit revision 34ee031 using configure() to this provider using explicit registration. Same framework, host routes and migration. 26 migrations on first boot, none pending after upgrade. Ledger and all sampled rows identical.

Run from the repository root on Linux with Cargo, Python 3, psql and a disposable test DATABASE_URL. Point PREVIOUS_KIT at the checkout preceding the provider commit. Use a second empty PostgreSQL database for UPGRADE_URL. Use absolute build paths.

    cd tests/fixtures/consumer
    cp ../../../Cargo.lock .
    cargo test
    cargo clippy --locked --all-targets -- -D warnings
    out=$(mktemp -d)
    sh build-upgrade.sh "$PREVIOUS_KIT" "$out"
    DATABASE_URL="$UPGRADE_URL" sh upgrade.sh "$out/before" "$out/after"
