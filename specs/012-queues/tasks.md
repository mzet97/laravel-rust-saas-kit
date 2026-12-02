# Tasks — SPEC-012: Queues

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | PruneExpiredInvitations job + daily schedule | commit `678458c` | `tests/jobs.rs` | VERIFIED |
| T-002 | Retry/backoff/timeout policy per job class | — | — | PLANNED |
| T-003 | E-mail/webhook/export/reconciliation jobs | — | — | PLANNED (SPEC-011/018) |
| T-004 | Failed-job inspection + redrive in admin | — | — | PLANNED (SPEC-016) |
