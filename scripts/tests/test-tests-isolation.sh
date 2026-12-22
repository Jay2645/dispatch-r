#!/bin/sh
# Tests that the other scripts/tests/test-*.sh leave the repository they run
# from alone. git gives a hook an absolute GIT_INDEX_FILE for `git commit -a`
# and `git commit <paths>`, and a test that inherited it would write its
# throwaway repository's files into the real index. The script points
# GIT_INDEX_FILE at a copy of an index, runs every other test, and checks that
# the copy still lists the same files. Run it from the repository root:
#
#     sh scripts/tests/test-tests-isolation.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

git init -q "$work/outer"
for name in one two three; do
    echo "$name" >"$work/outer/$name.txt"
done
git -C "$work/outer" add .
cp "$work/outer/.git/index" "$work/index"
before=$(GIT_INDEX_FILE="$work/index" git -C "$work/outer" ls-files)

for test in "$root"/scripts/tests/test-*.sh; do
    [ "$test" = "$root/scripts/tests/test-tests-isolation.sh" ] && continue
    GIT_INDEX_FILE="$work/index" sh "$test" >/dev/null 2>&1
    after=$(GIT_INDEX_FILE="$work/index" git -C "$work/outer" ls-files)
    if [ "$after" != "$before" ]; then
        echo "FAIL: ${test#"$root"/} changed the index it was given; it now lists:"
        echo "$after"
        failures=$((failures + 1))
        cp "$work/outer/.git/index" "$work/index"
    fi
done

[ "$failures" -eq 0 ] || exit 1
echo "test-tests-isolation: ok"
