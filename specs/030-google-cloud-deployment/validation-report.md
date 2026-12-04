# SPEC-030 — Validation Report (2026-12-04)

| Requirement | Verdict | Evidence |
|---|---|---|
| FR-GCP-001 image builds (backend+frontend, non-root, --locked) | PASS | `podman build` on host (docker build blocked by host crun perms); glibc mismatch caught and fixed (trixie runtime) |
| FR-GCP-002 `0.0.0.0:$PORT`, SIGTERM graceful | PASS | Container on PORT=18080: `Server running at http://0.0.0.0:18080`; stop log "Stopping. Waiting up to 20s for the work in progress." |
| FR-GCP-003 trust_proxies | PASS | `src/app.rs` + framework docs (middleware.md) |
| FR-GCP-004 migrations as job, not at boot | PASS (pipeline) / BLOCKED (execution) | Workflow + job definition committed; execution waits for Neon `DATABASE_URL` |
| FR-GCP-005 secrets in Secret Manager | PASS | `gcloud secrets list`: app-key, database-url (empty), stripe-secret-key, stripe-webhook-secret (test values, never printed) |
| FR-GCP-006 WIF/OIDC, no JSON keys | PASS | Pool/provider created, attribute condition on repo; GitHub variables set |
| FR-GCP-007 Cloud Run shape (0–2, 1CPU/512Mi, conc 40) | PENDING | In workflow deploy step; proven at first deploy |
| FR-GCP-008 public URL smoke tests | BLOCKED | Needs Neon connection string (owner action, asked 2026-12-04) |
| FR-GCP-009 rollback rehearsed | PENDING | Runbook in docs/deployment/guia-google-cloud.md §19; rehearsal after first deploy |
| NFR-GCP-001 budget alerts R$5/10/25/50 | PASS | Budget R$50 created (10/20/50/100% thresholds) |
| NFR-GCP-002 no local-fs dependency | PASS | DB-backed sessions/cache/queue audit (research.md) |
| SEC-GCP-001 Stripe test-only | PASS | Test keys in Secret Manager; fake provider refused in production (existing boot check) |
| SEC-GCP-002 runtime SA least privilege | PASS | `saas-kit-run` has secretAccessor only on the 4 app secrets (setup.sh) |
| Security workflow (cargo/npm audit) | PASS with documented exceptions | Dependabot PR #1 merged (aws-sdk-s3 1.112); remaining 10 RUSTSEC IDs are pinned inside laravel-rust 0.1.4's own stack — ignored in `.cargo/audit.toml` with justification, `cargo audit` rc=0 |
| App test suite | PASS | 97 Rust tests green locally (explicit DATABASE_URL; local env drift documented, CI unaffected) |

## Remaining owner action

Create the free Neon project and provide the connection string; then:
`gh workflow run deploy-google-cloud.yml` → migrations job → first
revision → smoke tests → public URL recorded here.
