# Plan — SPEC-003: Identity

- **Spec / Status:** SPEC-003 / APPROVED (retroactive)
- **Approach:** Use `Auth::validate` for password checking without authenticating, rotate the session into a pending-MFA state, then establish the standard session guard only after TOTP or recovery-code verification. API bearer tokens remain independent.
- **MFA library:** `totp-rs` 6.0.0 (MIT), using its RFC-compatible SHA-1 defaults, 6-digit/30-second tokens, 160-bit CSPRNG secrets, matched-step verification, and zeroization feature. The application encrypts TOTP secrets with `APP_KEY`; it stores recovery-code SHA-256 hashes only.
- **Surfaces:** auth handlers, MFA handler/middleware, user/recovery-code migrations, MFA Inertia pages, and private-channel authorization.
- **Test strategy:** HTTP flows cover enrollment, MFA gate, replay rejection, one-time recovery, per-account throttling, and private-channel denial before MFA.
