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
cp "$root/scripts/check-commit-form.py" scripts
git add .

# `expect STATUS MESSAGE` runs the hook on a commit message.
expect() {
    printf '%b' "$2" >message
    said=$(pre-commit run commit-form --hook-stage commit-msg --commit-msg-filename message 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "commit-form exits $status, not $1, for '$2': $said"
    # A hook that is missing exits 1 too, but only one that ran gives its ID.
    case "$1$said" in 0* | *"hook id: commit-form"*) ;; *) fail "commit-form did not run" ;; esac
}

# The hook checks a message only when this variable is set to 1.
export CLAUDE_CODE_CHILD_SESSION=1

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
expect 0 "Merge branch 'main' into roster\n"
expect 0 'fixup! Add the roster\n'

# The hook skips the messages that people write.
unset CLAUDE_CODE_CHILD_SESSION
expect 0 'Added the roster.\n'

[ "$failures" -eq 0 ] || exit 1
echo "test-commit-message: ok"
