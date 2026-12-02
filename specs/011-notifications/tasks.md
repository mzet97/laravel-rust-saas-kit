# Tasks — SPEC-011: Notifications

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Invitation e-mail job (retry/backoff/timeout) | jobs/send_invitation_email.rs | tests/notifications.rs (2) | VERIFIED |
| T-002 | In-app notification center (list/read, per-user) | handlers/notifications.rs, actions/notify.rs | tests/notifications.rs | VERIFIED |
| T-003 | Per-user/org channel preferences | — | — | PLANNED |
| T-004 | Dedupe + frequency controls for non-transactional mail | — | — | PLANNED |
| T-005 | Broadcast channel delivery | — | — | PLANNED (SPEC-020) |
