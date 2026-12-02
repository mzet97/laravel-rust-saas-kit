# Laravel Rust SaaS Kit — Constitution

Version: 1.0.0 | Ratified: 2026-12-02

Independent product. No official affiliation, certification, or endorsement by the Laravel team is claimed.

## Principle I — Rust First
All backend logic, security, business rules, workflows, and async processing MUST be implemented in Rust. Python, PHP, or Node.js MUST NOT replace the main backend. Node.js is allowed only for frontend build, test, and development tooling.

## Principle II — Framework First
Native Laravel Rust capabilities MUST be preferred. An external dependency MAY be added only when the framework does not offer the capability, the native implementation does not meet requirements, and a technical justification is documented in the relevant spec `research.md`.

## Principle III — Modular Monolith First
The application MUST remain a modular monolith with a single codebase and primary database. Microservices, Kubernetes, Kafka, RabbitMQ, or a service mesh MUST NOT be required by the first version. HTTP, queue, scheduler, workflow, and WebSocket processes run from the same artifact.

## Principle IV — Security by Design
Every sensitive operation MUST consider authentication, authorization, tenant isolation, validation, audit, and data protection. Hiding a frontend control is never an authorization control.

## Principle V — Tenant Isolation
No operation may access another tenant's data without explicit authorization. Tenant context is mandatory for all organization-scoped operations. Never trust a client-supplied `tenant_id` alone. Prefer 404 over 403 when disclosure of existence is a risk.

## Principle VI — Testability
Every relevant business rule MUST be verifiable by automated tests. Critical requirements need positive and negative tests. A feature is VERIFIED only with spec, acceptance criteria, implementation, passing related tests, and documentation.

## Principle VII — Observability
Critical operations MUST emit structured diagnostics sufficient to investigate failures without exposing secrets, passwords, tokens, or unnecessary personal/financial data. Money is never represented with floating point.

## Principle VIII — Developer Experience
The product MUST be simple to install, configure, understand, modify, and deploy. A developer MUST be able to run the Community edition locally without commercial services. The `saas-kit` CLI (`setup`, `doctor`, `make:module`) is part of this principle.

## Principle IX — Commercial Readiness (amended by ADR-013, 2026-12-02: the edition model is now a single open-source license with a revenue donation clause — above US$10,000/month attributable revenue, 10% monthly donation; see LICENSE and COMMERCIAL-LICENSE-FAQ.md)
The application MUST be distributable, documented, licensable, and prepared for commercial use. Community (MIT, original code) and Pro (proprietary draft, subject to legal review) editions MUST be separable by an auditable allowlist process. No invasive DRM and no mandatory remote license server.

## Principle X — No Overengineering
Boundaries MUST be explicit without layers, interfaces, or abstractions that bring no verifiable benefit. Follow the Laravel Rust skeleton conventions; adapt structure only with recorded justification. Copying a component to vary one behavior is prohibited when a hook, generic, or extension point can express the difference.

## Governance
- SDD cycle: CONSTITUTION → SPECIFY → CLARIFY → PLAN → CONTRACTS → TASKS → TEST → IMPLEMENT → VERIFY → DOCUMENT → RELEASE.
- Progressive SDD: full detail only for the current milestone (Just-in-Time Specification). Future specs carry scope, actors, and dependencies until their milestone starts.
- Extension boundaries: SaaS Core / Community modules / Pro modules / Customer modules / Example modules / Framework adapters. Buyers MUST be able to extend via documented extension points without editing the core.
- Community → Pro upgrade MUST preserve data: compatible migrations, conversion of existing resources to an initial tenant, backup before upgrade, rollback when technically possible, and automated migration tests.
- Amendments require a recorded decision in `docs/decisions/` and a version bump here.
