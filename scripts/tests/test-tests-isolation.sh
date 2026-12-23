#!/bin/sh
# Tests that the other scripts/tests/test-*.sh do not change the repository they
# run from. For `git commit -a` and `git commit <paths>`, git gives each hook
# the full path of the index in GIT_INDEX_FILE. A test that kept this setting
# would write the files of its throwaway repository into the real index. This
# script makes a small repository and copies its index. GIT_INDEX_FILE points at
# the copy while the other tests run. No test may change the list of files in
# the copy. Run the test from the repository root:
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
