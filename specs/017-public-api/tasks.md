# Tasks — SPEC-017: Public API

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Token guard + version/capabilities endpoints | `guards.rs`, `routes/api.rs` | guest 401 + catalog tests | VERIFIED |
| T-002 | Projects/invitations/members/billing resources | handlers | resource suites | VERIFIED |
| T-003 | OpenAPI contract, route-validated | `contracts/openapi.yaml` | manual route diff (verification.md) | IMPLEMENTED |
| T-004 | API key management (create/rotate/revoke, scopes) | — | — | PLANNED |
| T-005 | Rate-limit headers + interactive reference (Scalar) | — | — | PLANNED |
