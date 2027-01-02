#!/bin/sh
# Tests the option --repair of scripts/run-checks.sh. The test makes a throwaway
# repository with a few made-up hooks and runs the script there. Install
# pre-commit (https://pre-commit.com) first. Then run the test from the
# repository root:
#
#     sh scripts/tests/slow/test-repair-run.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP PRE_COMMIT_TO_REF

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

cd "$repo" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.invalid
mkdir -p scripts docs/process .github/workflows
cp "$root/scripts/compare-without-comments.py" "$root/scripts/pick-checks.py" scripts
cp "$root/scripts/find-shipping-files.py" scripts
echo 'scripts/brake.sh' >docs/process/protected-files.txt
cat >.pre-commit-config.yaml <<'END_OF_HOOKS'
repos:
  - repo: local
    hooks:
      - {id: roster, name: roster, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: compiler, alias: slow, name: compiler, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: boiler, alias: rust-steps, name: boiler, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: engine, alias: program-tests, name: engine, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: switch, alias: program-tests, name: switch, language: unsupported, entry: "true", pass_filenames: false, files: ^scripts/switch, stages: [manual]}
      - {id: signal, alias: program-tests, name: signal, language: unsupported, entry: test ! -e dark.txt, pass_filenames: false, files: ^scripts/signal, stages: [manual]}
      - {id: yard, alias: program-tests, name: yard, language: unsupported, entry: "true", pass_filenames: false, files: ^.github/workflows/, stages: [manual]}
      - {id: turntable, alias: mutation-tests, name: turntable, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
END_OF_HOOKS
echo 'dark.txt' >.git/info/exclude
git add .
git commit -q -m "The main branch"
git update-ref refs/remotes/origin/main HEAD
git checkout -q -b signals

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

# `expect STATUS TEXT CASE [OPTION...]` stages every file and runs the script.
# The test fails unless the script exits with STATUS and prints TEXT.
expect() {
    expected=$1
    text=$2
    name=$3
    shift 3
    git add .
    said=$(sh "$root/scripts/run-checks.sh" "$@" 2>&1)
    status=$?
    if [ "$status" -ne "$expected" ] || ! printf '%s\n' "$said" | grep -q "$text"; then
        fail "$name. The test expected status $expected and the text \"$text\". The script exited with status $status and printed: $said"
    fi
}

# `ran CHECK...` reports a failure if one of the checks did not run exactly
# once. `skipped CHECK...` reports a failure if one of them ran. Both functions
# read the output of the last run.
results() { printf '%s\n' "$said" | grep -Ec "^$1\.+(Passed|Failed)$"; }
ran() { for check in "$@"; do [ "$(results "$check")" -eq 1 ] || fail "$name: $check ran $(results "$check") times"; done; }
skipped() { for check in "$@"; do [ "$(results "$check")" -eq 0 ] || fail "$name: $check ran"; done; }
saved_in() { [ -f ".git/review-records/$1/$(git write-tree)" ] || fail "$name: the script saved no result in $1"; }
push() {
    git commit -q -m "$1"
    git update-ref refs/remotes/origin/signals HEAD
}

expect 2 'Give the ID' "no check after the option" --repair
expect 2 'Give the ID' "another option in place of the check" --repair --full

echo 'echo red' >scripts/signal.sh
expect 0 'you have not pushed a commit' "the first push" --repair signal
saved_in passed-checks
ran engine signal
push "Add a signal"

# The made-up hook `signal` fails until the file dark.txt is gone.
echo 'echo left' >scripts/switch.sh
touch dark.txt
expect 1 '^  signal$' "the failed check still fails" --repair signal
rm dark.txt
expect 0 'GitHub runs the checks' "a repair in a file that the failed check does not read" --repair signal
ran roster compiler engine switch signal turntable
skipped boiler yard
saved_in passed-after-repair
[ ! -e ".git/review-records/passed-checks/$(git write-tree)" ] || fail "the script saved a repair as a full run"
sh "$root/scripts/run-checks.sh" --has-passed "$(git write-tree)" || fail "--has-passed found no result of the repair"
# An earlier run on the same files skipped the slowest tests.
mkdir -p .git/review-records/passed-without-slow-tests
touch ".git/review-records/passed-without-slow-tests/$(git write-tree)"
push "Repair the signal"
sh "$root/scripts/run-checks.sh" --check-push || fail "--check-push refuses a repair"

# The next repair starts from the commit that passed every check, so `switch`
# runs again.
echo 'on: push' >.github/workflows/ci.yml
expect 0 'does not run the check "windows"' "a second repair, and two failed checks" --repair windows,yard
ran engine switch yard
skipped boiler signal
echo 'on: [push]' >.github/workflows/ci.yml
echo 'echo a # A comment' >scripts/switch.sh
expect 0 'GitHub runs the checks' "a dry run" --dry-run --repair yard
[ ! -e ".git/review-records/passed-after-repair/$(git write-tree)" ] || fail "a dry run saved a result"

echo 'a note' >>.pre-commit-config.yaml
sed -i.old '$s/^/# /' .pre-commit-config.yaml && rm .pre-commit-config.yaml.old
expect 0 'GitHub runs the checks' "a repair of the settings" --repair signal
ran boiler engine switch signal yard

git add .
echo 'on: pull_request' >.github/workflows/ci.yml
said=$(sh "$root/scripts/run-checks.sh" --repair signal 2>&1)
printf '%s\n' "$said" | grep -q 'not staged' || fail "the script skipped checks of a file that is not staged"

mkdir -p crates
echo 'fn load() {}' >crates/load.rs
expect 0 'changes crates/load.rs' "a branch that changes the program" --repair signal
ran boiler engine switch signal yard
saved_in passed-checks
echo 'fn unload() {}' >>crates/load.rs
expect 0 'also includes the failed checks' "a complete run after an edit that the failed check does not read" --repair windows,signal
ran engine signal
skipped switch yard
[ "$(printf '%s\n' "$said" | grep -c 'does not run the check "windows"')" -eq 2 ] ||
    fail "the script did not repeat the message about the check \"windows\" at the end"
rm -r crates
echo 'echo stop' >scripts/brake.sh
expect 0 'changes scripts/brake.sh' "a branch that changes a protected file" --repair signal
rm scripts/brake.sh
echo 'raise SystemExit(1)' >scripts/find-shipping-files.py
expect 0 'find-shipping-files.py failed' "the script that lists the files fails" --repair signal
ran boiler signal yard

[ "$failures" -eq 0 ] || exit 1
echo "test-repair-run: ok"
