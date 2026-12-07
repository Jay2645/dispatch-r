#!/bin/sh
# Tests scripts/check-change-size.sh on a throwaway repository. A change of
# 400 changed lines passes and one of 401 fails, whether staged or measured
# from a commit; removed lines count as well as added ones, and lock file
# lines are not counted. Run it from
# the repository root:
#
#     sh scripts/tests/test-check-change-size.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-change-size.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q .
git -c user.name=t -c user.email=t@example.com commit -q --allow-empty -m start
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

lines() {
    seq "$1" >"$2"
}

lines 400 a.rs
git add a.rs
sh "$script" 2>/dev/null || fail "400 staged lines were refused"

lines 401 a.rs
git add a.rs
sh "$script" 2>/dev/null && fail "401 staged lines were accepted"

lines 400 a.rs
lines 900 Cargo.lock
mkdir -p tools/x
lines 900 tools/x/package-lock.json
git add .
sh "$script" 2>/dev/null || fail "lock file lines were counted"

git -c user.name=t -c user.email=t@example.com commit -q -m one
lines 1 b.rs
git add b.rs
git -c user.name=t -c user.email=t@example.com commit -q -m two
sh "$script" HEAD~2 2>/dev/null && fail "401 lines since a commit were accepted"
sh "$script" HEAD~1 2>/dev/null || fail "1 line since a commit was refused"

# A change staged on top of another that is not committed: 300 lines over a
# staged 300, measured from the lower change's tree.
lines 300 c.rs
git add c.rs
lower=$(git write-tree)
cp .git/index .git/upper-index
lines 300 d.rs
GIT_INDEX_FILE=.git/upper-index git add d.rs
GIT_INDEX_FILE=.git/upper-index sh "$script" --cached "$lower" 2>/dev/null \
    || fail "300 lines over a staged change were refused when measured from its tree"
GIT_INDEX_FILE=.git/upper-index sh "$script" 2>/dev/null \
    && fail "600 staged lines were accepted when measured from HEAD"
git rm -q --cached c.rs
rm c.rs d.rs .git/upper-index

seq 401 700 >a.rs
git add a.rs
sh "$script" 2>/dev/null && fail "400 removed and 300 added lines were accepted"

[ "$failures" -eq 0 ] || exit 1
