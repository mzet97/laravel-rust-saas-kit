# Optional platform validation on Laravel Rust 0.7

The module registers six optional migrations via SaaSKitProvider. See ADR-016 for host discovery.

## Reproduction

Use disposable PostgreSQL 18 databases. Run cargo test --locked --features developer-platform --lib --test dp_market --test dp_oauth --test dp_host --test dp_events --test dp_runtime --test dp_registry --test dp_schema with RUST_TEST_THREADS=1. Run cargo test --locked --test dp_disabled without enabling the module. Run npm --prefix developer-sdk test, npm run types:check, npm run check, npm run build, cargo fmt --check and bash scripts/check-sdd.sh.

The enabled run passed 13 library tests and 30 integration tests. Five disabled tests passed separately. All 16 SDK tests passed. Formatting, frontend checks, build and structural audit passed. This is targeted coverage, not a full Kit regression run.

Both [external app scenarios](e2e.md) passed with fresh databases, 37 migrations each, a local database queue and installed Chrome through Playwright with the browser executable overridden in a temporary driver. The CLI received one event and saw HTTP 401 after revocation. The browser rejected and approved distinct requests. A failed delivery returned 503 before a successful retry with 200, one accepted event and no duplicates. Twelve local reads had a median of 4.27 ms. This small sample is not a production capacity estimate.

## Boundaries

The directory supports direct manager-approved installation. Its separate HTTPS /install link connects API clients. The publisher owns PKCE and state. Embedded launch tickets and permissions have HTTP coverage. The 43 enabled tests also passed with DP_BROWSER_FRAME=1 using Chrome and the separate HTTPS publisher fixture in e2e.md. A production third-party embedded interface, real provider settlement and production load testing are outside this verification. The billing record is a local approval with configurable allocation, not a charge. The SDK provides an opt-in rotation helper and a local scaffold. Multiple app processes need shared credential storage and serialization.

## Marketplace release checks

Run `cargo test --locked --no-fail-fast` for the default Kit and add `--features developer-platform` to exercise the module. Use the environment above with DP_BROWSER_FRAME=1. Use `node e2e/marketplace-install.mjs` for the separate browser fixture. The enabled build passed 220 tests and the default build passed 187 tests. Both runs completed with zero failures and zero ignored tests. The SDK passed 16 tests. TypeScript, Vite production build, formatting, lint, diff and SDD checks passed.

### Local resource sample

Run the compiled dp_runtime test binary with `--exact request_budgets_reset_and_are_separate_from_billing` on the disposable database. Each sample includes process startup, fixture creation, two authorizations, 60 allowed reads, a rejected read, a separate branch read, a simulated clock advance and a final read. On Windows, read PeakWorkingSet64 from the test process every 20 ms and measure wall time around its lifetime. Three debug runs during the wider suite took 1425, 887 and 753 ms with observed peaks of 37.4, 37.3 and 37.2 MiB. This excludes PostgreSQL, browser and worker memory. No production traffic, network latency or throughput is inferred from these samples.
