# Tasks — SPEC-028: Developer Experience

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | saas-kit setup/doctor | `src/bin/saas-kit.rs` | doctor all-green run | VERIFIED |
| T-002 | make:module generator (model/handler/spec/test) | `src/bin/saas-kit.rs` | smoke (Widget, cleaned) | IMPLEMENTED |
| T-003 | Public docs + showcase from catalog | registry + Docs pages | `tests/showcase.rs` | IMPLEMENTED |
| T-004 | make:crud / make:workflow / make:integration / new / upgrade | — | — | PLANNED |
| T-005 | Kit agent skills (billing, tenancy, SDD, security…) + prompt templates | — | — | PLANNED |
| T-006 | Seed/demo data polish + troubleshooting guide | seeders exist (skeleton) | — | PLANNED |
| T-007 | Preserve standalone boot | src/app.rs | AC-003 Full, Minimal and smoke | VERIFIED |
| T-008 | Independent Cargo host | tests/fixtures/consumer/src | AC-004 composition.rs | VERIFIED |
| T-009 | Populated upgrade | tests/fixtures/consumer/build-upgrade.sh | AC-005 upgrade.sh | VERIFIED |
