#!/bin/sh
# Tests check-dependencies.sh in a throwaway repository, with a stand-in for
# cargo-deny. Run this test from the repository root:
#
#     sh scripts/tests/test-check-dependencies.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR PRE_COMMIT_TO_REF

check=$(pwd)/scripts/check-dependencies.sh
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
mkdir "$folder/bin" "$folder/repo"
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

commit_crates() {
    echo "$1" >Cargo.lock
    git add Cargo.lock
    git -c user.name=t -c user.email=t@example.com commit -q -m "$1"
}

# stand_in <command> writes a cargo-deny that only runs the command.
stand_in() {
    printf '#!/bin/sh\n%s\n' "$1" >"$folder/bin/cargo-deny"
    chmod +x "$folder/bin/cargo-deny"
}

# expect <exit status> <text in the output> <PATH> <what is tested>
expect() {
    output=$(PATH="$3" /bin/sh "$check" 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "$4: exit status $status, expected $1"

    case $output in
    *"$2"*) ;;
    *) fail "$4: the output is '$output'" ;;
    esac
}

cd "$folder/repo" || exit 2
git init -q .
commit_crates "older crates"
commit_crates "newer crates"
echo "crates in no commit" >Cargo.lock

expect 0 "cargo-deny is not installed" "$folder/bin" "a computer without cargo-deny"

with_stand_in=$folder/bin:$PATH
stand_in 'echo "cargo-deny $*"'
expect 0 "cargo-deny --log-level error check bans sources licenses" "$with_stand_in" "crates that follow the rules"
stand_in 'echo "crate is banned"; exit 2'
expect 2 "crate is banned" "$with_stand_in" "a banned crate"
stand_in 'cat Cargo.lock'
expect 0 "newer crates" "$with_stand_in" "a run by hand"
export PRE_COMMIT_TO_REF=HEAD^
expect 0 "older crates" "$with_stand_in" "a push of an older commit"

[ "$failures" -eq 0 ] || exit 1
echo "test-check-dependencies: ok"
