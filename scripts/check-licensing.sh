#!/bin/sh
# Licensing consistency audit for 100% Open Source MIT (ADR-014).
# Fails (exit 1) when LICENSE is not standard MIT, Cargo.toml / package.json
# diverge from MIT, legacy fair-code / donation / Gumroad claims survive on
# public surfaces, or legacy license drafts exist in the repo or artifacts.
set -u

FAIL=0
err() { echo "LICENSING GAP: $1"; FAIL=1; }

# 1. Source-of-truth license files and manifests must declare standard MIT.
grep -q "^MIT License$" LICENSE || err "LICENSE is missing the standard MIT header"
grep -q "Permission is hereby granted, free of charge" LICENSE || err "LICENSE is missing the standard MIT grant text"
if grep -qiE "US\\\$10,000|donation|fair-code|source-available|DRAFT" LICENSE; then
    err "LICENSE still contains fair-code or donation clause terms"
fi

grep -q '^license = "MIT"$' Cargo.toml || err 'Cargo.toml must declare license = "MIT"'
grep -q '"license": "MIT"' package.json || err 'package.json must declare "license": "MIT"'
grep -q "MIT" README.md || err "README.md must state the MIT License"

# 2. Legacy fair-code / paid-edition / Gumroad files must stay deleted.
for obsolete in COMMERCIAL-LICENSE-FAQ.md LICENSE-PRO-DRAFT LICENSE-COMMUNITY docs/commercial/gumroad-product.md; do
    if [ -e "$obsolete" ]; then
        err "obsolete file still exists: $obsolete"
    fi
done

# 3. No stale fair-code, donation clause, or Gumroad claims on public surfaces.
if grep -rniE "US\\\$10,000|donation clause|donate 1%|1% of that month|fair-code|source-available|COMMERCIAL-LICENSE-FAQ|Gumroad|GUMROAD_PRODUCT_URL|not yet sold|proprietary draft license" \
    README.md resources/js/ src/ scripts/package-release.sh 2>/dev/null; then
    err "stale fair-code / donation / Gumroad reference found on a public surface"
fi

# 4. Generated artifacts carry LICENSE (MIT) and never legacy drafts.
if [ -d dist/early-access ]; then
    tar -tzf dist/early-access/laravel-rust-saas-kit-community-*.tar.gz 2>/dev/null | grep -q "LICENSE$" \
        || err "minimal artifact is missing LICENSE"
    if tar -tzf dist/early-access/laravel-rust-saas-kit-community-*.tar.gz 2>/dev/null | grep -qE "LICENSE-PRO-DRAFT|COMMERCIAL-LICENSE-FAQ"; then
        err "minimal artifact still ships legacy fair-code files"
    fi
fi

if [ "$FAIL" -eq 0 ]; then
    echo "Licensing audit: OK (100% MIT open source, no donation/fair-code/Gumroad leftovers)"
fi
exit $FAIL
