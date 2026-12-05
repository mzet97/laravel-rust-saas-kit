# Security Policy

Report vulnerabilities privately to the project owner; do not open public issues for undisclosed flaws. Never commit secrets, credentials, or production keys. Local demo credentials in `.env.example`/Compose are for development only; the demo seeder refuses to run in production unless `DEMO_MODE=true` is explicitly set and never grants `is_platform_admin = true`.

Release gates: cross-tenant isolation (fail-closed session writes + strict API-key `organization_id` binding), mandatory TOTP MFA + `session.regenerate()`, typed RBAC (`Role`/`Permission`), atomic payment webhook deduplication/retry, transactional quota/membership locks, HTTPS-only DNS-pinned outbound webhooks, forward-only migrations, backup/restore, secret protection, dependency audits, and Minimal/Full build verification must all pass with evidence. See [docs/security/threat-model.md](docs/security/threat-model.md) and [docs/security/audit-2026-12.md](docs/security/audit-2026-12.md).

## Automated security gates

`.github/workflows/security.yml` runs for pull requests, pushes to `main`, and a weekly schedule. Release and production-deploy workflows call it as a reusable prerequisite. It scans reachable Git history with Gitleaks, checks Rust advisories with `cargo audit` and `cargo deny`, checks Cargo and npm lockfiles with OSV-Scanner, runs `npm audit` across production and development dependencies, runs Semgrep security rules, scans source/configuration with Trivy, and checks GitHub Actions with `actionlint` and `zizmor`. It also creates a CycloneDX source SBOM. Production deploy separately scans the built image, creates an image SBOM, signs the image digest with keyless Cosign, and attaches attestations.

Critical and high findings fail the gate. Moderate findings are reported by the scanners for follow-up. Cargo advisory exceptions are empty by default; an exception must be represented both in `.cargo/audit.toml` and `.security-advisories.toml`, include owner approval, rationale, and mitigation, and expire within 90 days. Historical credentials must be revoked or rotated; removing a value from the current tree does not invalidate it or erase Git history.

Before enabling commercial releases or production deployment, repository owners must require the `CI` and `Security` checks in branch protection and configure required reviewers for the `release` and `production` GitHub environments. This repository checkout cannot verify or configure those remote settings.
