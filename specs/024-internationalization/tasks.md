# Tasks — SPEC-024: Internationalization

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Landing locales (en/pt/es) + switcher | resources/js/i18n.ts | build/E2E | VERIFIED |
| T-002 | Persisted per-user locale/timezone | migration 000021, profile::update_locale | tests/profile.rs | VERIFIED |
| T-003 | App chrome keys (dashboard) + Intl money/date helpers | Dashboard.tsx, i18n.ts | types/build | IMPLEMENTED |
| T-004 | String coverage: authenticated chrome done; e-mail templates + plural rules remain | Projects/Organizations/Profile pages | build + suites | IN_PROGRESS |
