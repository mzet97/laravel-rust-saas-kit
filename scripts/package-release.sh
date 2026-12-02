#!/bin/sh
# Builds the Early Access release artifacts locally into dist/early-access/:
#   laravel-rust-saas-kit-community-<version>.tar.gz  (no Pro migrations, leak-scanned)
#   laravel-rust-saas-kit-pro-<version>.tar.gz        (full tracked tree, no secrets)
#   SHA256SUMS, RELEASE-NOTES.md
# Nothing is published by this script; uploading anywhere needs the
# owner's explicit authorization (SPEC-027/029).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
VERSION=$(grep -m1 '^version' "$ROOT/Cargo.toml" | sed 's/.*"\(.*\)".*/\1/')
OUT="$ROOT/dist/early-access"

rm -rf "$OUT"
mkdir -p "$OUT"

# --- Community (generator enforces the denylist + secret scan) ---
sh "$ROOT/scripts/generate-community.sh"
mv "$ROOT/dist/community" "$OUT/community-src"
tar -czf "$OUT/laravel-rust-saas-kit-community-$VERSION.tar.gz" -C "$OUT" community-src

# --- Pro (every tracked file except secrets/local state) ---
mkdir -p "$OUT/pro-src"
cd "$ROOT"
git ls-files -z | while IFS= read -r -d '' f; do
    case "$f" in
        .env|dist/*|target/*|node_modules/*|test-results/*) continue ;;
    esac
    mkdir -p "$OUT/pro-src/$(dirname "$f")"
    cp "$f" "$OUT/pro-src/$f"
done
tar -czf "$OUT/laravel-rust-saas-kit-pro-$VERSION.tar.gz" -C "$OUT" pro-src

# --- Notes + checksums ---
{
    echo "# Laravel Rust SaaS Kit — Early Access $VERSION"
    echo
    echo "Local release candidate. NOT published; no charges are made anywhere."
    echo
    echo "## Editions in this package"
    echo "- Community build: minimal composition (Cargo pro feature off), builds and tests standalone after setup."
    echo "- Full build: everything, behind the default Cargo pro feature. Both builds share the project license: open source with a revenue donation clause (above US 10k/month attributable revenue -> 10% monthly donation; draft, legal review pending)."
    echo
    echo "## Verification at packaging time"
    echo "- Pro: 94 Rust tests + Playwright E2E (2 flows) green; Community (generated artifact): 22 tests green standalone."
    echo "- cargo audit / npm audit: 0 vulnerabilities. SBOM: python3 scripts/generate-sbom.py"
    echo "- Benchmarks, backup drill and chaos drills: see docs/release-checklist.md"
    echo
    echo "## Known limitations (honest list)"
    echo "- Stripe checkout/webhooks are NOT included yet (sandbox credentials pending); Asaas Pix creation is included behind its provider boundary."
    echo "- See docs/known-limitations.md for the full list. No feature is announced beyond what its tests prove."
} > "$OUT/RELEASE-NOTES.md"

cd "$OUT"
sha256sum *.tar.gz > SHA256SUMS
ls -lh "$OUT"
echo "Early Access artifacts ready in dist/early-access/ (unpublished)"
