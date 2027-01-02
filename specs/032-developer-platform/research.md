# Scope and framework choices

The starting point is v0.3.0 at 6b6541c. The lockfile selects laravel-rust 0.1.4. Its bundled guides in the Cargo package are the API reference, including [migration registration](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/migrations.md), [models](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/models.md), [testing](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/testing.md) and [database transactions](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/database.md).

- Identity and policy live in User, TenantContext, typed Permission and web middleware. The existing ApiTokens guard authenticates a user. A separate grant check is required because an installation must never inherit user API rights.
- Kit projects, files, AI providers, tenant billing and user API keys remain outside app grants. Use native queued jobs, existing HMAC signing and safe HTTP transport, audit and the same primary Postgres database. No provider credentials are needed.
- Existing usage metering records billable use under plan limits. Short-lived per-installation request limits need a bounded atomic counter. Approval is a durable database decision tied to an installation generation. Interactive decisions need no polling workflow.
- Privacy changes must accompany tables naming a user, including export and erasure coverage under SPEC-031.
- Reference behaviors come from the [Shopify app guides](https://shopify.dev/docs/apps/build), [API overview](https://shopify.dev/docs/api), [RFC 9700](https://www.rfc-editor.org/rfc/rfc9700.html) and [PKCE](https://www.rfc-editor.org/rfc/rfc7636.html). The implementation uses Kit naming and resources.

## Version-specific integration points

The installed package is the authority for framework calls. The secondary documentation index had no version-specific entry for 0.1.4.

| Bundled guide | Kit use |
| --- | --- |
| [Authentication](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/authentication.md) and [Inertia](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/inertia.md) | Session extraction, management pages and consent share existing web middleware. The installation API accepts a separate scoped principal. |
| [Database](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/database.md) and [queues](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/queues.md) | Commit the signed event's identity and encrypted delivery first. Dispatch a job containing only its delivery ID via `db::after_commit`. |
| [Scheduling](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/scheduling.md) | A compiled task requeues a bounded batch every minute. The disabled artifact omits the task. |
| [Testing](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/testing.md) and [HTTP client](https://docs.rs/crate/laravel-rust/0.1.4/source/docs/http-client.md) | Use isolated database copies, a fake queue, controlled time and fake transport for deterministic recovery, then a real worker and loopback receiver for integration. |
