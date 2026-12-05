# ADR-014: 100% Open Source MIT License (supersedes ADR-013 and ADR-009)

- **Status:** Accepted (owner decision, 2026-12-05)

**Context.** Earlier licensing models explored a split Community (MIT) + Pro (proprietary) model (ADR-009) and a fair-code license with a 1% revenue donation clause above US$10,000/month (ADR-013). Those models introduced legal ambiguity, non-OSI status, and commercial friction for adopters building real applications on top of the kit.

**Decision.** The entire `laravel-rust-saas-kit` codebase is released under the standard, OSI-approved **MIT License** (`LICENSE`), with **no donation clause, no revenue threshold, no paid editions, no Gumroad gating, and no DRM**.

**Consequences.**
- `LICENSE` holds the standard MIT License for original project code; `LICENSE.md` retains the unmodified MIT notice from the upstream Laravel skeleton (documented in `THIRD_PARTY_NOTICES.md`).
- Legacy fair-code/commercial artifacts (`COMMERCIAL-LICENSE-FAQ.md`, `LICENSE-COMMUNITY`, `LICENSE-PRO-DRAFT`, `docs/commercial/gumroad-product.md`, `GUMROAD_PRODUCT_URL`) are deleted.
- The Cargo `pro` feature (`default = ["pro"]`) remains purely as an optional technical composition switch (minimal build via `--no-default-features` vs. full SaaS build), with both builds 100% MIT open source.
- `scripts/check-licensing.sh` enforces MIT consistency in `LICENSE`, `Cargo.toml`, `package.json`, `README.md`, frontend surfaces, and release artifacts.
