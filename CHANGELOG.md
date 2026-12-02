# Changelog

All notable changes are documented here (Keep a Changelog format). Versions follow the kit's release policy; upgrade guides accompany breaking changes.

## [Unreleased]

### Added
- Official Laravel Rust 0.1.4 skeleton foundation (Laravel CLI 0.3.0) renamed to `laravel-rust-saas-kit`.
- SDD governance: constitution, progressive spec index, SPEC-000/001/002, framework capability matrix, STRIDE threat model summary, traceability matrix.
- Projects example module (single-tenant, upgrade-ready `organization_id`), health endpoints (`/health/live`, `/health/ready`), stateless API-token guard for `/api/v1/projects`.
- Commercial landing page with Community vs Pro comparison, experimental pricing, Early Access section, SEO/Open Graph metadata.
- `saas-kit` CLI: `setup`, `doctor`, `make:module`.
- Docker Compose local stack (PostgreSQL, Redis, MinIO, Mailpit) and multi-stage non-root Dockerfile.
