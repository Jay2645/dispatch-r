#!/bin/sh
# Runs `vale sync` with the grammars of the Vale (https://vale.sh/) release that
# the commit hooks pin. The hook builds Vale from source, so the program calls
# itself "master" and cannot pick the release on its own. The script reads the
# release from the "# frozen:" comment beside the pinned commit. Dependabot
# updates the two together. The commit hooks run it from the repository root,
# with Vale on the path.

set -u
release=$(grep -A1 'repo: https://github.com/vale-cli/vale$' .pre-commit-config.yaml |
    sed -n 's/.*# frozen: \(v[0-9.]*\).*/\1/p')
if [ -z "$release" ]; then
    echo "vale-sync: the Vale hook's rev in .pre-commit-config.yaml has no '# frozen: vX.Y.Z' comment" >&2
    exit 1
fi
VALE_GRAMMARS_URL="https://github.com/vale-cli/vale/releases/download/$release" \
    exec vale sync --if-needed --plain-progress
