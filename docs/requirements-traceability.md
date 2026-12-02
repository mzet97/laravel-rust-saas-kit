# Requirements Traceability

| Req | Spec | Task | Module | Implementation | Test | Result | State |
|---|---|---|---|---|---|---|---|
| FR-001 (foundations) | SPEC-000 | T-001 | Core | Skeleton bootstrap | `cargo test` (skeleton) | See PROJECT_STATUS.md | IN_PROGRESS |
| FR-002 (Community useful alone) | SPEC-000 | T-002 | Community | Landing + Projects (M1) | Playwright smoke (planned) | — | PLANNED |
| FR-005 (Community→Pro upgrade) | SPEC-001 | T-005 | Tenancy | — | Migration test (planned) | — | PLANNED |
| FR-006 (saas-kit CLI) | SPEC-001 | T-006 | CLI (`src/bin/saas-kit.rs`) | doctor/setup/make:module | CLI integration test | — | PLANNED |
| SEC-001 (no cross-tenant leak) | SPEC-000/004 | T-010 | Tenancy | — | Cross-tenant suite (M2) | — | PLANNED |

Updated per increment; VERIFIED requires passing tests + docs.

| FR (org switching) | SPEC-004 | T-013 | Tenancy | `TenantContext::active_for_user` + session switcher | `tests/switching.rs` | 3 passed | IMPLEMENTED |
| FR (subscriptions) | SPEC-008 | T-014 | Billing | `actions::billing` + `/api/v1/billing/*` | `tests/subscriptions.rs` | 3 passed | IMPLEMENTED |
| FR (metering) | SPEC-009 | T-015 | Metering | `actions::metering` + API wiring | `tests/metering.rs` | 2 passed | IMPLEMENTED |
| FR (admin/audit) | SPEC-016/015 | T-016 | Admin | `/admin`, `/admin/audit` + `AuditLog` | `tests/admin.rs` | 2 passed | IMPLEMENTED |

| FR (member management) | SPEC-006 | T-017 | Organizations | `/api/v1/organizations/{org}/members/*` + transfer | `tests/members.rs` | 5 passed | IMPLEMENTED |
| FR (queue jobs) | SPEC-012 | T-018 | Jobs | `PruneExpiredInvitations` + scheduler | `tests/jobs.rs` | 1 passed | IMPLEMENTED |
