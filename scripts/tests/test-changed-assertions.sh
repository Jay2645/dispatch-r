#!/bin/sh
# Tests scripts/changed-assertions.sh on a throwaway repository. The script must
# list each of these lost assertions:
#
# - an assertion in a unit test inside a Rust (https://www.rust-lang.org/)
#   source file
# - every assertion in a test file that was deleted
# - a "|| fail" and an "expect" in a shell test beside its script
# - an assertion on a line that starts with "--"
#
# Only code files count, so an "assert" removed from SQL is not listed. A change
# to tests and documents alone gives no note. The script compares the change
# with a base commit. The script must fail if that commit is missing, or if the
# commit and the change have no history in common. Run the test from the
# repository root:
#
#     sh scripts/tests/test-changed-assertions.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/changed-assertions.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.invalid

mkdir -p src tests
cat >src/lib.rs <<'RS'
pub fn double(x: u8) -> u8 { x * 2 }
#[test]
fn doubles() {
    assert_eq!(double(2), 4);
    assert!(double(0) == 0);
}
RS
cat >tests/test_old.py <<'PY'
def test_old():
    assert 1 + 1 == 2
PY
cat >notes.sql <<'SQL'
-- assert this view stays read-only
SELECT 1;
SQL
cat >setup.sh <<'SH'
cat <<'TEXT'
-- assert this view stays read-only
TEXT
SH
echo '# Notes' >README.md
mkdir -p scripts/tests
echo 'echo done >out' >scripts/run.sh
cat >scripts/tests/test-run.sh <<'SH'
sh scripts/run.sh
[ -f out ] || fail "no output"
expect 0 "it runs"
SH
git add . && git commit -q -m base

git checkout -q -b change
cat >src/lib.rs <<'RS'
pub fn double(x: u8) -> u8 { x.saturating_mul(2) }
#[test]
fn doubles() {
    assert_eq!(double(2), 4);
}
RS
git rm -q tests/test_old.py
printf 'SELECT 1;\n' >notes.sql
printf "cat <<'TEXT'\nTEXT\n" >setup.sh
echo 'echo finished >out' >scripts/run.sh
printf 'sh scripts/run.sh\n' >scripts/tests/test-run.sh
git commit -q -am change

# shellcheck disable=SC2016 # the backticks are Markdown, not the shell's
expected='### Test assertions changed or removed

The change also touches non-test code. Check that these still prove what they did:

- `scripts/tests/test-run.sh`: `[ -f out ] || fail "no output"`
- `scripts/tests/test-run.sh`: `expect 0 "it runs"`
- `setup.sh`: `-- assert this view stays read-only`
- `src/lib.rs`: `    assert!(double(0) == 0);`
- `tests/test_old.py`: `    assert 1 + 1 == 2`'

actual=$(sh "$script" main)

if [ "$actual" != "$expected" ]; then
    echo "test-changed-assertions: FAILED"
    echo "expected:"
    echo "$expected"
    echo "got:"
    echo "$actual"
    exit 1
fi
git checkout -q -b documents main
printf 'def test_old():\n    pass\n' >tests/test_old.py
echo 'More notes.' >>README.md
git commit -q -am documents
documents=$(sh "$script" main)
if [ -n "$documents" ]; then
    echo "test-changed-assertions: FAILED: a change to tests and documents alone gave a note:"
    echo "$documents"
    exit 1
fi
git checkout -q change

missing=$(sh "$script" no-such-branch 2>&1)
status=$?
if [ "$status" -eq 0 ] || ! echo "$missing" | grep -q "no-such-branch"; then
    echo "test-changed-assertions: FAILED: a missing base gave exit status $status and said:"
    echo "$missing"
    exit 1
fi
git checkout -q --orphan unrelated
git commit -q --allow-empty -m unrelated
git checkout -q change
unrelated=$(sh "$script" unrelated 2>&1)
status=$?
if [ "$status" -eq 0 ]; then
    echo "test-changed-assertions: FAILED: a base with no common history gave exit status 0 and said:"
    echo "$unrelated"
    exit 1
fi
echo "test-changed-assertions: ok"
