# Laravel Rust SaaS Kit

> Build your next SaaS with Rust, without rebuilding the foundations.

A 100% open-source (MIT) SaaS starter kit built natively on [Laravel for Rust](https://laravel.com/rust) — typed models, mandatory MFA, organizations & typed RBAC, Stripe/Asaas billing, queues, durable workflows, and Inertia + React in one Rust framework. **Independent project: no official affiliation, certification, or endorsement by the Laravel team is claimed.**

## Build Profiles (100% MIT Open Source)

| | Minimal build (`--no-default-features`) | Full build (default `pro` feature) |
|---|---|---|
| License | **MIT License** (`LICENSE`) — 100% open source | **MIT License** (`LICENSE`) — 100% open source |
| Includes | Auth foundation, mandatory MFA, dashboard shell, React/Inertia/Tailwind, Projects example, Docker local stack, `saas-kit` CLI | Everything in Minimal + multi-tenancy, organizations, typed RBAC, Stripe/Asaas billing, entitlements, durable workflows, admin, audit, API keys, webhooks, files, AI gateway |

The entire project is **100% open source under the OSI-approved MIT License** — free for personal and commercial use with zero royalties, no revenue restrictions, and no DRM.

## Quick Start (Community)

Prerequisites: Rust 1.99+, Node 22/24, Docker.

```bash
# 1. Start local services (in this distrobox environment, prefix with distrobox-host-exec)
docker compose up -d postgres redis minio mailpit

# 2. Configure
cargo run --bin saas-kit -- setup     # creates .env from .env.example
cargo run --bin saas-kit -- doctor    # verifies toolchain, config, DB, Redis, storage

# 3. Migrate and run
cargo run --bin laravel-rust-saas-kit -- migrate
cargo run --bin laravel-rust-saas-kit          # http://127.0.0.1:8000
npm run build                                   # frontend assets (or npm run dev for Vite)
```

Demo: open `/` for the commercial landing page and `/projects` (login required) for the removable Projects example module. Health: `/health/live`, `/health/ready`, framework `/up`.

![Landing](docs/screenshots/landing.png)

![Dashboard with the guided tour](docs/screenshots/dashboard.png)

![Durable workflow runs](docs/screenshots/workflows.png)

## Install the `saas-kit` CLI

Prebuilt binaries for Linux (x86_64, ARM64), macOS (Intel, Apple Silicon) and Windows (x86_64) are attached to every [GitHub Release](https://github.com/mzet97/laravel-rust-saas-kit/releases).

**Linux / macOS (one command):**

```bash
curl -fsSL https://raw.githubusercontent.com/mzet97/laravel-rust-saas-kit/main/scripts/install.sh | sh
```

The installer detects your OS/architecture, downloads the matching `saas-kit-<version>-<target>.tar.gz`, and installs to `~/.local/bin` (override with `SAAS_KIT_INSTALL_DIR`, pin a version with `SAAS_KIT_VERSION=v0.1.0`).

**Windows:** download `saas-kit-<version>-x86_64-pc-windows-msvc.zip` from the release page, unzip, and add the folder to your `PATH`.

**From crates.io (any platform with Rust):**

```bash
cargo install laravel-rust-saas-kit   # installs `saas-kit` (and the app server binary)
```

**Verify:** `saas-kit doctor` inside your project checks the toolchain, config, database, Redis and storage.

## `saas-kit` CLI

- `saas-kit setup` — create `.env` from `.env.example` when missing.
- `saas-kit doctor` — check dependencies, versions, config, database, Redis, and storage; exits non-zero with actionable fixes.
- `saas-kit make:module <Name>` — generate model + handler + SDD spec + test (explicit wiring steps printed; the build never breaks silently).
- `new`, `make:crud`, `make:workflow`, `make:integration`, `upgrade` are specified requirements gated on verified framework capabilities and report their status honestly until implemented.

## Architecture

Modular monolith, single codebase and database. Boundaries: SaaS Core / Community modules / Pro modules / Customer modules / Example modules (Projects) / Framework adapters. Community data upgrades to Pro via forward migrations that create an initial tenant and backfill ownership (backup first; rollback = new forward migration, per framework rules), covered by automated migration tests.

See `docs/architecture/framework-capability-matrix.md`, `docs/security/threat-model.md`, `docs/requirements-traceability.md`, `PROJECT_STATUS.md`, and `ROADMAP.md`.

## Development

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --locked
npm run types:check && npm run check && npm run build
```

Spec-Driven Development: `.specify/memory/constitution.md` governs; specs in `specs/` are detailed Just-in-Time per milestone.

## License

100% Open Source under the **MIT License** — see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Free for personal and commercial use, with zero royalties and no DRM.
