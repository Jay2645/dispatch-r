#!/bin/sh
# Tests scripts/check-protected-files.sh on a throwaway repository. The last
# test fails if this repository's list of protected files and the deny rules in
# .claude/settings.json name different files. Run the test from the repository
# root:
#
#     sh scripts/tests/test-check-protected-files.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

root=$(pwd)
script="$root/scripts/check-protected-files.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

# Runs the script and checks the exit status and the output. Pass the expected
# exit status, some words that the output should contain, and a name for the
# test. To test a branch, add the base commit as a fourth argument.
expect() {
    said=$(sh "$script" ${4:+"$4"} 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "$3: exits $status, not $1: $said"
    case $said in *"$2"*) ;; *) fail "$3: the output has no \"$2\": $said" ;; esac
}

expect_nothing() {
    expect 0 "" "$@"
    [ -z "$said" ] || fail "$1: prints $said"
}

cd "$repo" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.invalid
mkdir -p docs/process src
cat >docs/process/protected-files.txt <<'LIST'
# A comment.

src/stop.rs
src/sign_in.rs
docs/process/protected-files.txt
LIST
echo stop >src/stop.rs
echo sign in >src/sign_in.rs
echo other >src/stop.rs.md
git add . && git commit -q -m base

expect_nothing "no change"

echo more >>src/stop.rs.md
echo unstaged >>src/stop.rs
git add src/stop.rs.md
expect_nothing "a staged change to another file"

git add src/stop.rs
expect 1 "src/stop.rs" "an edited file"
expect 1 "SKIP=check-protected-files" "the way to commit a change that the task names"

git reset -q --hard
git rm -q src/stop.rs
expect 1 "src/stop.rs" "a deleted file"

git reset -q --hard
git mv src/sign_in.rs src/login.rs
expect 1 "src/sign_in.rs" "a renamed file"

git reset -q --hard
sed -i.old '/stop/d' docs/process/protected-files.txt
echo more >>src/stop.rs
git add docs src/stop.rs
expect 1 "docs/process/protected-files.txt" "a change to the list"
expect 1 "src/stop.rs" "a file taken off the list and edited"

git commit -q -m "change protected files"
expect 0 "::notice file=docs/process/protected-files.txt," "a branch that changes the list" HEAD~1
expect 0 "::notice file=src/stop.rs," "a branch that takes a file off the list and edits the file" HEAD~1
expect_nothing "a branch with no protected change" HEAD
expect 2 "no-such-branch" "a missing base" no-such-branch

git rm -q docs/process/protected-files.txt
expect 2 "protected-files.txt" "a missing list"

git reset -q --hard
echo "# Nothing" >docs/process/protected-files.txt
git add docs
expect 1 "docs/process/protected-files.txt" "an emptied list"

cd "$root" || exit 2
# The check-protected-files hook runs only before a commit, because it reads the
# staged files.
hook=$(pre-commit run check-protected-files --all-files --hook-stage pre-push 2>&1)
case $hook in *"No hook with id"*) ;; *) fail "the check-protected-files hook runs on a push" ;; esac

listed=$(grep -v '^#' docs/process/protected-files.txt | grep . | sort)
denied=$(python3 -c '
import json
for rule in json.load(open(".claude/settings.json"))["permissions"]["deny"]:
    print(rule.removeprefix("Edit(/").removesuffix(")"))
' | sort)
[ "$listed" = "$denied" ] || fail "The deny rules in settings.json do not match protected-files.txt. The deny rules name: $denied"

for file in $listed; do
    [ -f "$file" ] || fail "protected-files.txt names $file, and that file does not exist"
done

[ "$failures" -eq 0 ] || exit 1
echo "test-check-protected-files: ok"
