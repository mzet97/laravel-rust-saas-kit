# Architecture Decision Records

| ADR | Decision | Status |
|---|---|---|
| 001 | Modular Monolith | Accepted (Constitution III) |
| 002 | Laravel Rust First | Accepted (Constitution II) |
| 003 | Shared DB, Shared Schema, Tenant Discriminator | Accepted for Pro M2; Community stores nullable `organization_id` from day one |
| 004 | PostgreSQL primary | Accepted (skeleton default) |
| 005 | Redis for cache/queue coordination | Accepted (skeleton feature) |
| 006 | React + Inertia | Accepted (skeleton default) |
| 007 | PaymentProvider abstraction (Stripe first, Asaas optional, Fake test-only) | Planned M2/M4 |
| 008 | Native Durable Workflows (no custom engine) | Planned demo M2 |
| 009 | Community/Pro distribution by auditable allowlist; Cargo features are composition, not protection | Accepted |
| 010 | AI Provider Abstraction (optional AI Gateway) | Planned M4 |
| 011 | Tenant Context Propagation (never trust client tenant id) | Accepted (design), M2 implementation |
| 012 | Transactional Outbox for critical events | Planned M3 |

Each ADR expands into a full record when its milestone starts (progressive SDD). Alternatives and consequences are recorded there, not retroactively invented.
