# ADR-017 · Installation authority in an optional module

Accepted for local implementation.

A developer organization owns code registrations, clients and releases. A consuming organization owns the decision to install, with a mandatory branch. The developer's role never authorizes a call into the consumer. An installation generation identifies a particular approval. Credentials additionally bind the client generation. Re-evaluate live status and manager membership at use time. Deny stale work even when it was queued before a change.

Compile the module with `developer-platform` (implies `pro`). Register its forward-only migrations as a second embedded directory so an installation can opt in later. Turning the switch off removes entry points and preserves data. The host supplies capabilities at startup. Third parties receive scoped HTTP access only. The host owns all business mutations.

Synthetic sandbox tenants are dedicated organizations. Production client access and sandbox client access are disjoint. Local callbacks require explicit opt-in and development context. Marketplace allocations are local accounting records. No settlement or external payment authority is implied.
