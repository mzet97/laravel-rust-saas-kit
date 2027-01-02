# SPEC-032 · Developer platform

## Capability requirements

- An operator MAY compile a developer platform into the full Kit. Disabled builds MUST skip its routes, jobs and migrations. Existing users, organizations, memberships, MFA, legal consent, account restrictions and audit history remain authoritative.
- An enrolled manager SHALL be able to register a private service or agent, provision distinct clients, create immutable releases and test in a separate sandbox organization. A private production app stays within its owner organization. A public production app MUST pass independent review and publication.
- A manager of the installing organization SHALL authorize a specific registered redirect, release, branch and set of capabilities. Every credential MUST be bound to its client and installation. New permissions require fresh consent. Removed membership, suspension, uninstall, rotation, revocation and expiry must deny access.
- Consumers SHALL register their own scopes, business actions, topics and extension points. Apps MUST use public HTTP contracts, with version and usage enforcement. Agents and services share the same approval and audit rules. No AI provider is required.
- Developers SHALL be able to receive signed, deduplicated webhook events and inspect attempts. Managers SHALL be able to approve paid entitlements and inspect the integer revenue allocation without moving money.

## Acceptance scenarios

1. Given two organizations, two branches and several installations, a valid code exchanged once permits only the selected resource and version. Wrong paths, expired credentials and missing scopes fail without exposing foreign data.
2. Given a published upgrade, an old token never gains permissions. After re-consent, outstanding old grants fail. After uninstall or suspension the installation cannot submit or execute work.
3. Given an action proposal, approval executes once only after revalidation. Duplicate delivery, transient failure, retry exhaustion and invalid signatures are observable with synthetic fixtures.
4. A public release is absent until approved and published. A developer cannot approve their own submission. Payment allocation is explicit and idempotent.
5. An external demo exercises authorization, token use, actions, callbacks and revocation without a Kit database connection. Regressions and measured resource use are recorded before release.
