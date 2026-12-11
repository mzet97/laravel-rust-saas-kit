# SPEC-028: Developer Experience

- **ID / Status:** SPEC-028 / IN_PROGRESS (CLI + docs slices implemented)
- **Milestone / Edition:** M1+ / Community + Pro

## Context / Problem / Objectives
The buyer's first hour decides the product: scripted setup, honest errors, module generators and AI-agent skills that follow the architecture.

## Scope
`saas-kit` CLI (setup/doctor/make:module implemented; new/make:crud/make:workflow/make:integration/upgrade specified), bootstrap/seed/demo data, troubleshooting guides, `.agents/skills` for architecture/Laravel Rust/modules/billing/frontend/testing/security/deployment/SDD, prompt templates for common agent tasks.

## Out of Scope (deferred)
Interactive installers, hosted sandboxes, video material.

## Functional Requirements
- FR-001: A developer MUST run the Community edition locally from a short doc with no commercial credentials.
- FR-002: Generators MUST emit working code + spec + tests + docs and print explicit wiring steps.
- FR-003: Agent skills MUST encode the constitution rules (tenant safety, money, framework-first) with validation criteria and prohibited patterns.
- FR-004: An independent application can install the kit's provider and compose its own native providers using a Cargo dependency.
- SEC-001: The consuming application retains explicit session guard setup. Kit pages and downstream protected routes retain mandatory MFA and enforce tenant membership and permissions on the server.
- NFR-001: Demo credentials MUST be clearly local-only and disabled in production builds.

## Acceptance Criteria
- AC-001: Given a clean machine, when the short guide is followed, then the app runs and `saas-kit doctor` passes. (verified locally this project)
- AC-002: Given `saas-kit make:module Widget`, then model/handler/spec/test are generated and the build stays green after printed wiring.
- AC-003: Given either build profile, running the standalone app preserves its route, middleware, migration and CLI behavior.
- AC-004: Given a separate Full host with the documented provider, a fresh database contains both kit and host migrations and authenticated users can access kit pages and the host's scoped feature. A different tenant and a member without write permission cannot mutate the first tenant's rows.
- AC-005: Given a database initialized with the previous dependency, updating the dependency and rerunning migrations preserves organization, user and domain records and registers each pending migration once.

## Dependencies
SPEC-001 foundation. Skills expansion continues per milestone; upgrade command lands with SPEC-027.
