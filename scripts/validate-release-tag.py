#!/usr/bin/env python3
"""Validate a release tag before it is used by release automation."""

import re
import sys


TAG = re.compile(r"v(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\Z", re.ASCII)


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: validate-release-tag.py vMAJOR.MINOR.PATCH", file=sys.stderr)
        return 2

    tag = sys.argv[1]
    if len(tag) > 64 or TAG.fullmatch(tag) is None:
        print("release tag must be vMAJOR.MINOR.PATCH with decimal components", file=sys.stderr)
        return 1

    print(tag)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
