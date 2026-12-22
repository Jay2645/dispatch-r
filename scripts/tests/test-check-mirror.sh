#!/bin/sh
# Tests scripts/check-mirror.sh on throwaway repositories. Run the tests from
# the repository root:
#
#     sh scripts/tests/test-check-mirror.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-mirror.sh"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git init -q --bare "$work/mirror"
git init -q -b main "$work/repo"
cd "$work/repo" || exit 2
now=$(date +%s)
failures=0

commit() {
    GIT_COMMITTER_DATE="@$((now - $1 * 3600)) +0000" \
        git -c user.name=t -c user.email=t@example.com commit -q --allow-empty -m "$1 hours old"
}

expect() {
    said=$(sh "$script" "$work/mirror" 2>&1)
    status=$?
    [ "$status" -eq "$1" ] && return
    echo "FAIL: $2 gave exit code $status, not $1: $said"
    failures=$((failures + 1))
}

commit 72
expect 2 "a mirror with no main branch"

git push -q "$work/mirror" main
expect 0 "a mirror with the same commits"

commit 23
expect 0 "a mirror missing a commit from 23 hours ago"

git reset -q --hard HEAD~1
commit 25
commit 1
expect 1 "a mirror missing a commit from 25 hours ago"

case $said in
    *"25 hours old"*) ;;
    *)
        echo "FAIL: the message did not give 25 hours as the age of the oldest missing commit: $said"
        failures=$((failures + 1))
        ;;
esac

git reset -q --hard HEAD~2
git checkout -q -b branch
commit 50
git checkout -q main
commit 3
git -c user.name=t -c user.email=t@example.com merge -q -m merge branch
expect 0 "a mirror missing a 50-hour-old commit that was merged just now"

git push -q "$work/mirror" main
git reset -q --hard HEAD~1
commit 2
expect 1 "a mirror with a commit that main lacks"

rm -rf "$work/mirror"
expect 2 "a mirror that cannot be reached"

[ "$failures" -eq 0 ] || exit 1
echo "check-mirror: all tests passed"
