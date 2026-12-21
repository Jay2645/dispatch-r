#!/bin/sh
# Checks that the Vale release whose grammars the commit hooks fetch is the
# release the Vale hook is pinned to. The hook builds Vale from source, so the
# grammar URL in its `vale-sync` entry names the release by hand, and a bump of
# the hook's rev (Dependabot makes these) has to move it too. Run it from the
# repository root, optionally naming the configuration file to read:
#
#     sh scripts/check-vale-pin.sh [.pre-commit-config.yaml]

set -u
config=${1:-.pre-commit-config.yaml}
pinned=$(grep -A1 'repo: https://github.com/vale-cli/vale$' "$config" |
    sed -n 's/.*# frozen: \(v[0-9.]*\).*/\1/p')
fetched=$(sed -n 's|.*VALE_GRAMMARS_URL=https://github.com/vale-cli/vale/releases/download/\(v[0-9.]*\) .*|\1|p' "$config")

if [ -z "$pinned" ] || [ "$pinned" != "$fetched" ]; then
    echo "check-vale-pin: the Vale hook is pinned to '$pinned' but fetches grammars from '$fetched'; make them the same release" >&2
    exit 1
fi
