#!/bin/sh
set -eu

validator="$(dirname "$0")/../scripts/validate-release-tag.py"

valid() {
    python3 "$validator" "$1" >/dev/null
}

invalid() {
    if python3 "$validator" "$1" >/dev/null 2>&1; then
        printf 'expected invalid release tag to be rejected: %s\n' "$1" >&2
        exit 1
    fi
}

valid v0.1.0
valid v12.34.56
invalid 0.1.0
invalid v01.2.3
invalid v1.2
invalid 'v1.2.3; touch /tmp/release-tag-injection'

printf 'Release tag validation tests passed.\n'
