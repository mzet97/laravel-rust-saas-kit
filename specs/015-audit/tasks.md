# Tasks — SPEC-015: Audit

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | AuditLog model + record action | `models/audit_log.rs`, `actions/audit.rs` | suite | VERIFIED |
| T-002 | Producers: org/project/member/subscription events | handlers | `tests/admin.rs` | VERIFIED |
| T-003 | Admin read views | `/admin`, `/admin/audit` | gate tests | VERIFIED |
| T-004 | Auth-event coverage (login/failures/MFA/logout) without credential data | `handlers/auth.rs`, `handlers/mfa.rs` | `tests/auth.rs` | IMPLEMENTED |
| T-005 | Retention policy: purge audit records older than 365 days | `jobs/prune_audit_logs.rs`, daily scheduler | `tests/audit_retention.rs` | IMPLEMENTED |
| T-006 | Per-tenant audit UI and export | — | — | PLANNED |
