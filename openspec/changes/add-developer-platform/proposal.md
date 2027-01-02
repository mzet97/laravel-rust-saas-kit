# Add an optional developer platform

## Why

External applications need tenant consent, a bounded contract and an independent lifecycle. An organization member's personal token cannot represent an installation, its branch or a reviewed release.

## What Changes

- Add an opt-in Cargo feature, forward migrations, developer enrollment and a manager dashboard.
- Introduce a release registry, sandbox tenants, confidential OAuth clients, pinning, approval and suspension.
- Publish a versioned API, signed event outbox, extension launches, agent actions and local billing allocations.
- Supply an OpenAPI document, JavaScript SDK and an external loopback app.

## Impact

The feature includes the Kit's full organization model. Default and minimal builds retain their existing routes and schema. HTTP, worker and scheduler use the same artifact and host configuration. There is no new runtime service. See [SPEC-032](../../../specs/032-developer-platform/spec.md) and [ADR-017](../../../docs/decisions/adr-017-developer-platform.md).
