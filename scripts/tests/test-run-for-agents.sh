#!/bin/sh
# Tests scripts/run-for-agents.sh in a throwaway repository. The test also runs
# the commit hooks that use the script. Install pre-commit first. Then run the
# test from the repository root:
#
#     sh scripts/tests/test-run-for-agents.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP
unset CLAUDE_CODE_CHILD_SESSION

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$repo" || exit 2
git init -q .
mkdir -p docs/process scripts
cp "$root/.pre-commit-config.yaml" .
cp "$root/scripts/run-for-agents.sh" "$root/scripts/check-commit-form.py" "$root/scripts/check-commit-wording.sh" "$root/scripts/clean-backups.sh" "$root/scripts/check-protected-files.sh" scripts
echo docs/process/protected-files.txt >docs/process/protected-files.txt
git add .

# `expect STATUS CASE` gives the script the command `exit 3`, then checks the
# exit status of the script. Status 3 means that the script ran the command.
# Status 0 means that the script skipped it.
expect() {
    sh scripts/run-for-agents.sh sh -c 'exit 3' 2>/dev/null
    status=$?
    [ "$status" -eq "$1" ] || fail "$2: the script exited with status $status instead of $1"
}

# `expect_hook STATUS HOOK` gives a hook a badly written commit message, then
# checks the exit status of the hook. In an agent's clone, both hooks fail. The
# commit-form hook refuses the message. The commit-wording hook stops because the
# throwaway repository has no settings for Vale (https://vale.sh/).
expect_hook() {
    printf 'Added the roster.\n' >message
    said=$(pre-commit run "$2" --hook-stage commit-msg --commit-msg-filename message 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "the hook $2 exited with status $status instead of $1. It printed: $said"
}

# `expect_cleanup COUNT` runs the hook that deletes old backups. The test fails
# unless clean-backups.sh prints COUNT lines.
expect_cleanup() {
    count=$(pre-commit run clean-backups --hook-stage post-commit 2>&1 | grep -c '^clean-backups: ')
    [ "$count" -eq "$1" ] || fail "the hook printed $count lines from clean-backups, not $1"
}

# `expect_protected STATUS` runs the hook that refuses a change to a protected
# file, then checks the exit status of the hook. In the throwaway repository,
# docs/process/protected-files.txt lists only itself. In an agent's clone, the
# hook fails because the test has staged a protected file.
expect_protected() {
    said=$(pre-commit run check-protected-files --hook-stage pre-commit 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "the hook check-protected-files exited with status $status instead of $1. It printed: $said"
}

expect 0 "a person's clone"
expect_protected 0
expect_cleanup 0
expect_hook 0 commit-form
expect_hook 0 commit-wording

CLAUDE_CODE_CHILD_SESSION=1 expect 3 "CLAUDE_CODE_CHILD_SESSION=1"
CLAUDE_CODE_CHILD_SESSION=0 expect 0 "CLAUDE_CODE_CHILD_SESSION=0"

git config dispatchr.agent true
expect 3 "dispatchr.agent is true"
expect_cleanup 1
expect_protected 1
expect_hook 1 commit-form
expect_hook 1 commit-wording

git config dispatchr.agent false
expect 0 "dispatchr.agent is false"

git config dispatchr.agent maybe
expect 1 "dispatchr.agent has a value that git refuses"

[ "$failures" -eq 0 ] || exit 1
echo "test-run-for-agents: ok"
