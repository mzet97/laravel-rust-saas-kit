# Known Limitations

- Laravel Rust 0.1.4 is beta (0.x); breaking API changes are possible before 1.0. The kit pins the validated version and verifies APIs by compile proofs.
- Migrations are forward-only in the framework; rollback means a new forward migration.
- Laravel Rust 0.1.4 has no native MFA guide; the kit uses `totp-rs` 6.0.0 and encrypts TOTP/webhook signing secrets with `APP_KEY`. Back up and rotate `APP_KEY` with a migration plan before changing it.
- Legal templates (Terms/Privacy, Pro license draft) require legal review; no LGPD/GDPR compliance is claimed automatically.

- Community distribution: editions are separated by the Cargo `pro` feature and both are CI-tested (Pro 80 tests, Community 15); the generator produces a denylist-filtered, secret-scanned candidate. Remaining: physical per-edition packaging (license files, trimmed migrations) per SPEC-027 T-004.
- Stripe/Asaas: only the `PaymentProvider` boundary, state machine, and entitlement domain exist; hosted checkout, webhooks, and reconciliation require sandbox credentials and are not yet implemented. AI Gateway, admin console, public API keys UI, search, and realtime remain planned (see ROADMAP.md).
