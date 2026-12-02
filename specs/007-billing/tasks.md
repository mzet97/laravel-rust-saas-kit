# Tasks — SPEC-007: Billing

| Task | Description | Implementation | Test | State |
|---|---|---|---|---|
| T-001 | Money type + plan catalog | `src/support/billing.rs` | `tests/billing.rs` | VERIFIED |
| T-002 | PaymentProvider boundary + fake production guard | `billing.rs` support/handlers | fake-forbidden test + 503 path | VERIFIED |
| T-003 | Stripe hosted checkout + customer portal | — | — | BLOCKED (sandbox credentials) |
| T-004 | Stripe webhooks (signing, idempotency, reconciliation) | — | — | BLOCKED (sandbox credentials, SPEC-018) |
| T-005 | Asaas (Pix/boleto) optional provider | — | — | PLANNED (M4) |
| T-006 | Invoices UI | — | — | PLANNED |
