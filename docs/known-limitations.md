# Known Limitations

- **Laravel Rust 0.3.0 (0.x beta):** breaking API changes are possible before 1.0. Cargo.lock records the validated version and verifies APIs via compile proofs and automated tests.
- **Forward-only migrations:** rollback means authoring a new forward migration, per framework conventions.
- **MFA & Encrypted Secrets:** `laravel-rust 0.3.0` has no native MFA guide; the kit uses `totp-rs 6.0.0` and encrypts TOTP secrets, BYOK AI keys, and webhook signing secrets with `APP_KEY`. Back up and plan key rotation before changing `APP_KEY`.
- **MIT License (OSI-approved):** the entire codebase is 100% open source under `LICENSE` (MIT). Any optional Terms of Service / Privacy Policy templates for downstream products still require counsel review; no automatic LGPD/GDPR compliance is claimed.
- **Asaas incoming webhooks:** Stripe checkout, signed webhooks, and subscription activation are validated end-to-end; Asaas PIX charge creation is implemented, while Asaas incoming webhook reconciliation awaits production credentials.
