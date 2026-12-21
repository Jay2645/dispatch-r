#!/bin/sh
# Lists test assertions that a change removed or rewrote, when the same change
# also touches code that is not a test. A test that quietly gets weaker next to
# a code change is what a reviewer most needs to see. Every changed Rust,
# Python, JavaScript, and shell file is read, even one that is not a test file,
# because Rust keeps unit tests in the same file as the code. This only prints a
# note (Markdown, for a job summary); it fails only when it cannot work out the
# change, so a missing base is never mistaken for "nothing to note". Usage:
#
#     sh scripts/changed-assertions.sh origin/main
#
# Why our own: judging whether tests got weaker is cargo-mutants' job, and it
# runs on every pull request. That takes minutes and answers "is a mutation
# caught?", not "which assertions did this change touch?". No linter or review
# tool lists the assertion lines a diff removed; this is a cheap pointer so a
# reviewer reads them, and makes no judgment of its own.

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
