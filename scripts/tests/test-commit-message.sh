#!/bin/sh
# Tests the hook commit-form in .pre-commit-config.yaml on a throwaway
# repository. It needs pre-commit. Run it from the repository root:
#
#     sh scripts/tests/test-commit-message.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP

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
mkdir scripts
cp "$root/.pre-commit-config.yaml" .
cp "$root/scripts/run-for-agents.sh" "$root/scripts/check-commit-form.py" scripts
git add .

# `expect_exactly STATUS MESSAGE` runs the hook on a commit message.
expect_exactly() {
    printf '%b' "$2" >message
    said=$(pre-commit run commit-form --hook-stage commit-msg --commit-msg-filename message 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "commit-form exits $status, not $1, for '$2': $said"
    # A hook that is missing exits 1 too, but only one that ran gives its ID.
    case "$1$said" in 0* | *"hook id: commit-form"*) ;; *) fail "commit-form did not run" ;; esac
}

# `expect STATUS MESSAGE` adds an `Assisted-by:` line to the message. Then it
# runs the hook on the message.
expect() {
    expect_exactly "$1" "$2\\nAssisted-by: LLM\\n"
}

# The hook checks only the messages of LLM agents.
git config dispatchr.agent true

expect 1 'Added the roster\n\nA locomotive is picked from the roster.\n'
expect 1 'Fixes the roster\n\nThe list was empty.\n'
expect 1 'added the roster\n\nThe list was empty.\n'
expect 1 'Updating the roster\n\nThe list was empty.\n'
expect 1 'Add the roster.\n\nA locomotive is picked from the roster.\n'
expect 0 'Add the roster\n\nAdded cars need a list.\n'
expect 0 'Bring the roster up to date\n\nThe list was empty.\n'
expect 0 'Fixed-width names line up in the roster\n\nThe list was ragged.\n'
expect 0 'Address cars by number\n\nTwo cars can share a name.\n'

expect 1 'Add the roster\n'
expect 1 'Merge the two lists\n'
expect 1 'Add the roster\n\n# Please enter the commit message.\n'
expect 1 'Add the roster\n\nCo-Authored-By: Sam <sam@example.com>\n'
expect 1 'Add the roster\nA locomotive is picked from the roster.\n'
expect 0 'Add the roster\n\nA locomotive is picked from the roster.\n'
expect 0 'Add the roster\n\n\n- A locomotive is picked from the roster.\n'
expect 0 '\nAdd the roster\n\nA locomotive is picked from the roster.\n'

expect_exactly 1 'Add the roster\n\nA locomotive is picked from the roster.\n'
expect_exactly 1 'Add the roster\n\nA locomotive is picked from the roster.\n\nAssisted-by:\n'
expect_exactly 1 'Add the roster\n\nThe list was empty.\n\nAssisted-by: LLM\n\nCo-Authored-By: Sam <sam@example.com>\n'
expect_exactly 0 'Add the roster\n\nThe list was empty.\n\nAssisted-by: LLM\nCo-Authored-By: Sam <sam@example.com>\n'
expect_exactly 0 'Add the roster\n\nThe list was empty.\n\nAssisted-by: a tool\n\n# Please enter the commit message.\n'
expect_exactly 0 "Merge branch 'main' into roster\n"
expect_exactly 0 "Merge remote-tracking branch 'origin/main'\n"
expect_exactly 0 'Merge pull request #12 from sam/roster\n'
expect_exactly 1 'Merge commit checks into the roster\n\nA locomotive is picked from the roster.\n'
expect_exactly 0 'fixup! Add the roster\n'
expect_exactly 0 'squash! Add the roster\n'

# If a person runs check-commit-form.py by hand without --agent, the script
# accepts a message with no `Assisted-by:` line.
printf 'Add the roster\n\nThe list was empty.\n' >message
said=$(python3 scripts/check-commit-form.py message) || fail "the script refused a person's message: $said"

[ "$failures" -eq 0 ] || exit 1
echo "test-commit-message: ok"
