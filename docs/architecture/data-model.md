# Data Model (ER) — as migrated

Source of truth: `database/migrations/` (25 forward-only migrations, `000000`–`000024`). IDs are `i64` identity keys; timestamps are UTC `Timestamp`. Money is integer minor units (never stored as float).

## Entities & Relationships

- **users** (`id`, `name`, `email` UNIQUE, `email_verified_at?`, `password` hash, `remember_token?`, `api_token?` [hash only, indexed], `is_platform_admin` bool default `false`, `mfa_enabled` bool default `false`, `mfa_secret_encrypted?` [`APP_KEY` encrypted], `mfa_last_step?`, timestamps)
  - 1—N **projects**, **organizations** (`owner_id`), **mfa_recovery_codes**, **app_notifications**, **notification_preferences**, **user_preferences**; N—N organizations via **organization_memberships**.
- **mfa_recovery_codes** (`id`, `user_id` FK→users CASCADE, `code_hash` [SHA-256], `used_at?`, timestamps)
- **organizations** (`id`, `owner_id` FK→users CASCADE, `name`, `slug` UNIQUE, `deletion_requested_at?`, timestamps)
  - 1—N memberships, invitations, subscriptions, usage_records, usage_counters, files, api_keys, webhook_endpoints, ai_provider_configs, ai_conversations, projects.
- **organization_memberships** (`id`, `organization_id` FK CASCADE, `user_id` FK CASCADE, `role` default `member`, `UNIQUE(organization_id, user_id)`)
- **organization_invitations** (`id`, `organization_id` FK CASCADE, `email`, `role` default `member`, `token_hash` UNIQUE [SHA-256 only], `expires_at`, `accepted_at?`, `INDEX(organization_id, email)`)
- **projects** (`id`, `user_id` FK→users CASCADE, `organization_id?` indexed [nullable for Minimal→Full backfill], `name`, `description?`, `status` default `active`, timestamps)
- **subscriptions** (`id`, `organization_id` FK CASCADE, `plan_slug` indexed, `status` default `trialing`, `provider` default `fake`, `provider_customer_id?`, `provider_subscription_id?` UNIQUE, `current_period_end?`, timestamps)
- **usage_records** (`id`, `organization_id` FK CASCADE, `metric` indexed, `amount` default `1`, `period` `YYYY-MM` indexed, `idempotency_key` UNIQUE, timestamps)
- **usage_counters** (`id`, `organization_id` FK CASCADE, `metric`, `period`, `used` default `0`, `UNIQUE(organization_id, metric, period)`, timestamps)
- **files** (`StoredFile` model: `id`, `organization_id` FK CASCADE, `user_id` FK CASCADE, `name`, `storage_key`, `size_bytes`, `content_type?`, timestamps)
- **api_keys** (`id`, `organization_id` FK CASCADE, `user_id` FK CASCADE, `name`, `token_hash` UNIQUE [SHA-256 only], `scopes?`, `expires_at?`, `last_used_at?`, timestamps)
- **webhook_endpoints** (`id`, `organization_id` FK CASCADE, `url` [HTTPS-only], `secret_encrypted` [`APP_KEY` encrypted], `events`, `active`, timestamps)
- **webhook_deliveries** (`id`, `webhook_endpoint_id` FK CASCADE, `event_type`, `status`, `response_code?`, `attempts`, `last_error?`, timestamps)
- **incoming_webhook_events** (`id`, `provider` indexed, `event_id` UNIQUE, `event_type` indexed, `payload_hash` [SHA-256 digest only — raw payload dropped in `000023`], `processed_at?`, timestamps)
- **app_notifications** (`id`, `user_id` FK CASCADE, `organization_id?`, `title`, `body`, `read_at?`, timestamps)
- **notification_preferences** (`id`, `user_id` FK CASCADE, `category`, `in_app`, `mail`, timestamps)
- **ai_provider_configs** (`id`, `organization_id` FK CASCADE, `provider`, `model?`, `api_key_encrypted?` [`APP_KEY` encrypted], timestamps)
- **ai_conversations** & **ai_messages** (per-tenant, per-user AI conversation history + token counts)
- **user_preferences** (`id`, `user_id` FK CASCADE, `locale`, timestamps)
- **audit_logs** (`id`, `organization_id?` indexed, `user_id?` indexed, `action`, `resource_type`, `resource_id?`, timestamps) — append-only, 365-day scheduled pruning.
- **features** (framework table: `name`, `scope`, `value`, `UNIQUE(name, scope)`)

Framework-owned: **sessions**, **cache/cache_locks**, **jobs/failed_jobs** (queue), and the five workflow tables created by `laravel::workflow::tables!()` (runs, steps, waits, resumes, inbox) — never hand-edited.

## Tenancy, Uniqueness & Concurrency Rules

- Every tenant-owned row carries `organization_id` (projects keep it nullable only to support the Minimal→Full upgrade backfill; all Full writes set it via fail-closed `TenantContext::from_session_for_write` or `TenantContext::for_api_request`).
- Uniqueness is enforced at the database layer where duplicates would corrupt state: e-mail, org slug, membership pair, invitation token hash, API key token hash, provider subscription id, incoming webhook `event_id`, usage idempotency key, usage counter triple, feature `(name, scope)`.
- Concurrency invariants (`PR #26`): project count quota, storage byte quota (SQL `SUM(size_bytes)` + orphan storage cleanup), member role/removal last-owner check, atomic ownership transfer, invitation acceptance, and Stripe webhook deduplication/retry (`processed_at IS NULL` reprocess) all execute inside `db::transaction_with_attempts(3)` with `lock_for_update()`.
- Personal data & retention: users (name/e-mail), audit actor ids (365-day pruning job), expired/unaccepted invitations (pruning job), organization deletion (7-day grace workflow).
