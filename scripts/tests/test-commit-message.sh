#!/bin/sh
# Tests the hooks commit-summary and commit-body in .pre-commit-config.yaml on a
# throwaway repository. It needs pre-commit. Run it from the repository root:
#
#     sh scripts/tests/test-commit-message.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP

config=$(pwd)/.pre-commit-config.yaml
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$repo" || exit 2
git init -q .
cp "$config" .
git add .pre-commit-config.yaml

# `expect STATUS HOOK MESSAGE` runs one hook on a commit message.
expect() {
    printf '%b' "$3" >message
    said=$(pre-commit run "$2" --hook-stage commit-msg --commit-msg-filename message 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "$2 exits $status, not $1, for '$3': $said"
    # A hook that is missing exits 1 too, but only one that ran gives its ID.
    case "$1$said" in 0* | *"hook id: $2"*) ;; *) fail "$2 did not run" ;; esac
}

expect 1 commit-summary 'Added the roster\n\nA locomotive is picked from the roster.\n'
expect 1 commit-summary 'Fixes the roster\n\nThe list was empty.\n'
expect 1 commit-summary 'added the roster\n\nThe list was empty.\n'
expect 1 commit-summary 'Updating the roster\n\nThe list was empty.\n'
expect 1 commit-summary 'Add the roster.\n\nA locomotive is picked from the roster.\n'
expect 0 commit-summary 'Add the roster\n\nAdded cars need a list.\n'
expect 0 commit-summary 'Bring the roster up to date\n\nThe list was empty.\n'
expect 0 commit-summary 'Fixed-width names line up in the roster\n\nThe list was ragged.\n'
expect 0 commit-summary 'Address cars by number\n\nTwo cars can share a name.\n'

expect 1 commit-body 'Add the roster\n'
expect 1 commit-body 'Merge the two lists\n'
expect 1 commit-body 'Add the roster\n\n# Please enter the commit message.\n'
expect 1 commit-body 'Add the roster\n\nCo-Authored-By: Sam <sam@example.com>\n'
expect 1 commit-body 'Add the roster\nA locomotive is picked from the roster.\n'
expect 0 commit-body 'Add the roster\n\nA locomotive is picked from the roster.\n'
expect 0 commit-body 'Add the roster\n\n\n- A locomotive is picked from the roster.\n'
expect 0 commit-body '\nAdd the roster\n\nA locomotive is picked from the roster.\n'
expect 0 commit-body "Merge branch 'main' into roster\n"
expect 0 commit-body 'fixup! Add the roster\n'

[ "$failures" -eq 0 ] || exit 1
echo "test-commit-message: ok"
