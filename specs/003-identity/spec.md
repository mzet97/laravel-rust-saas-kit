# SPEC-003: Identity

- **ID / Status:** SPEC-003 / IMPLEMENTED (retro-spec from code, 2026-12-02)
- **Milestone / Edition:** M1–M2 / Community + Pro

## Context / Problem / Objectives
Every SaaS needs accounts before anything else. Implement registration, session authentication and account entry points natively, without inventing framework APIs.

## Scope
Register, login, logout, dashboard entry, session guard, bcrypt password hashing, lower-cased unique e-mails, `api_token` hash column (used by SPEC-017), platform-admin flag column (used by SPEC-016).

## Out of Scope (deferred)
E-mail verification *enforcement* (RequireVerifiedEmail gate), OAuth social login, session-device management UI, account deletion/data export — specified as future work in this spec's tasks, not implemented. MFA TOTP is mandatory for interactive sessions; API bearer tokens use their separate guard. Verification links, password reset and profile/password change are implemented below.

## Actors / User Stories
Guest (registers, logs in), User (reaches dashboard, logs out), API client (bearer token, SPEC-017).

## Functional Requirements
- FR-001: Registration MUST create the user via `create!(User)` (bcrypt), start onboarding exactly once, and require MFA enrollment before dashboard access.
- FR-002: Login MUST validate the password, require a TOTP or one-time recovery code, and only then establish the session; wrong credentials MUST return to the form as guest with a validation error.
- FR-003: Logout MUST invalidate the session and clear Inertia history.
- FR-004: Guests hitting protected pages MUST be redirected to `/login`; JSON clients receive 401.
- NFR-001: Plain-text passwords MUST never be persisted or logged (`Password`/`PasswordHash` types, `#[serde(skip)]`).
- SEC-001: E-mails MUST be normalized lowercase before uniqueness checks (PostgreSQL case sensitivity).

## Business Rules / Invariants
- BR-001: One account per normalized e-mail (`unique(User::email)` validation).
- BR-002: Regenerate the session after password validation before storing the pending MFA identity; regenerate again when MFA completes and the authenticated session is established.

## Acceptance Criteria
- AC-001: Given valid registration data, when the guest registers, then they must enroll in MFA before reaching `/dashboard`. (`tests/auth.rs`)
- AC-002: Given a wrong password, when login is attempted, then the request redirects back and the visitor remains a guest.
- AC-003: Given a guest, when they open `/dashboard`, then they are redirected to `/login`.

## Dependencies / Constraints / Success Metrics
Depends on SPEC-001 foundation (session guard registered in `src/app.rs`). Verified by `tests/auth.rs` and `tests/realtime.rs`.
