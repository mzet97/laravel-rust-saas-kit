# Known Limitations

- Laravel Rust 0.1.4 is beta (0.x); breaking API changes are possible before 1.0. The kit pins the validated version and verifies APIs by compile proofs.
- Migrations are forward-only in the framework; rollback means a new forward migration.
- MFA TOTP, API-key management, and webhook signing have no dedicated native guide in 0.1.4; implementation requires a justified external crate or audited own code (tracked per spec).
- Legal templates (Terms/Privacy, Pro license draft) require legal review; no LGPD/GDPR compliance is claimed automatically.
