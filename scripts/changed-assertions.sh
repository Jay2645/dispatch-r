#!/bin/sh
# Lists test assertions that a change removed or rewrote, when the same change
# also touches code that is not a test. A test that quietly gets weaker next to
# a code change is what a reviewer most needs to see. Every changed Rust
# (https://www.rust-lang.org/), Python (https://www.python.org/), JavaScript,
# and shell file is read. Rust unit tests sit in the same file as the code, so
# reading only the test files would miss them. The script only prints a note
# (Markdown, for a job summary). If git cannot work out the change, the script
# fails. Usage:
#
#     sh scripts/changed-assertions.sh origin/main
#
# Similar tools: cargo-mutants judges whether tests got weaker, on every pull
# request. cargo-mutants takes minutes, and it does not list the assertions that
# a change touched. This script lists the assertion lines that a diff removed,
# for a reviewer to judge.

# TODO: run scripts/changed-assertions.py in the automatic checks, and delete
# this script and its test. This script lists an assertion even if a change only
# moves the assertion to another file.
set -u

base=${1:-origin/main}
if ! git rev-parse --verify --quiet "$base^{commit}" >/dev/null; then
    echo "changed-assertions: cannot find the base commit $base; fetch it first" >&2
    exit 2
fi
if ! git merge-base "$base" HEAD >/dev/null; then
    echo "changed-assertions: $base and HEAD share no history; in a shallow clone, fetch more of it" >&2
    exit 2
fi
range="$base...HEAD"
test_files='(^|/)tests?/|_tests?\.|\.test\.|\.spec\.|(^|/)test_[^/]*\.py$'

# The code files, as git pathspecs.
set -- '*.rs' '*.py' '*.js' '*.mjs' '*.sh'

if ! git diff --name-only "$range" -- "$@" | grep -vE "$test_files" | grep -q .; then
    exit 0
fi

# Rust, Python, and JavaScript assertions and test markers, and the shell
# tests' own words: "|| fail ..." and a line that starts with "expect". awk -v
# would turn the backslashes in the pattern into escapes, so it is passed
# through the environment, which awk reads as written.
ASSERTION='(assert|#\[test\]|expect\(|should_panic|(^|[^[:alnum:]_])fail[[:space:]]|^[[:space:]]*expect[[:space:]])'
export ASSERTION

# Removed lines (those starting with "-") that held an assertion or a test
# marker. The "---" and "+++" lines name the file only in the header that
# comes before a file's first "@@"; a deleted file is named by "--- a/".
changed=$(git diff -U0 "$range" -- "$@" | awk '
    /^diff --git / { header = 1; next }
    header && /^--- a\// { file = substr($0, 7); next }
    header && /^\+\+\+ b\// { file = substr($0, 7); next }
    /^@@/ { header = 0; next }
    header { next }
    /^-/ && substr($0, 2) ~ ENVIRON["ASSERTION"] { printf "- `%s`: `%s`\n", file, substr($0, 2) }
')

if [ -n "$changed" ]; then
    echo "### Test assertions changed or removed"
    echo
    echo "The change also touches non-test code. Check that these still prove what they did:"
    echo
    echo "$changed"
fi
exit 0
