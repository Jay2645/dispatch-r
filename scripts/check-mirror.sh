#!/bin/sh
# Fails when a mirror of this repository is missing a commit that reached the
# main branch more than a day ago, or has a commit that the main branch lacks.
# Run the script on an up-to-date main branch with its full history:
#
#     sh scripts/check-mirror.sh https://example.com/our-mirror
#
# Similar tools: the mirroring actions on GitHub's marketplace push to a mirror
# and need a key to it. This script only reads, so no key is stored on GitHub.

set -u

day=86400

listing=$(git ls-remote --exit-code "$1" refs/heads/main) || {
    echo "check-mirror: could not read the main branch of $1." >&2
    exit 2
}
mirrored=${listing%%[!0-9a-f]*}

if ! git merge-base --is-ancestor "$mirrored" HEAD 2>/dev/null; then
    echo "check-mirror: the mirror has commit $mirrored, which the main branch lacks." >&2
    exit 1
fi

# The commit date is the date of the merge, because GitHub sets a new one when
# it merges a pull request.
oldest_missing=$(git log --first-parent --format=%ct "$mirrored..HEAD" | tail -n 1)
age=$(($(date +%s) - ${oldest_missing:-$(date +%s)}))

if [ "$age" -gt "$day" ]; then
    echo "check-mirror: the oldest commit missing from the mirror is $((age / 3600)) hours old. Push the main branch to the mirror." >&2
    exit 1
fi
