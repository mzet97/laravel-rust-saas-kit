# Verification — SPEC-003

- **Date:** 2026-12-05
- **Commands:** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo test --locked --no-default-features`, `npm run types:check`, `npm run check`, `npm run build`
- **Result:** all commands passed. `tests/auth.rs` covers mandatory MFA enrollment/challenge, TOTP replay rejection, one-time recovery, per-account guessing limits, and login behavior. `tests/realtime.rs` verifies private channels deny password-only sessions.
- **Residual gaps:** OAuth, session-device management, account recovery without recovery codes, and account deletion/data export remain in `tasks.md`.
