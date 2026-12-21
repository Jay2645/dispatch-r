#!/bin/sh
# Tests scripts/check-vale-pin.sh on the real configuration, which must pass,
# and on a copy whose Vale rev was bumped without its grammar URL, which must
# fail. Run it from the repository root:
#
#     sh scripts/tests/test-check-vale-pin.sh

set -u
copy=$(mktemp)
trap 'rm -f "$copy"' EXIT

if ! sh scripts/check-vale-pin.sh; then
    echo "test-check-vale-pin: the real configuration was refused" >&2
    exit 1
fi
sed 's/# frozen: v3\.[0-9.]*$/# frozen: v9.9.9/' .pre-commit-config.yaml >"$copy"
if sh scripts/check-vale-pin.sh "$copy" 2>/dev/null; then
    echo "test-check-vale-pin: a rev bumped without its grammar URL was let through" >&2
    exit 1
fi
echo "test-check-vale-pin: ok"
