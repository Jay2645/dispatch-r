#!/bin/sh
# Tests the doc comment length limit in scripts/check-comments.sh on a
# throwaway repository. A doc comment with six lines of text before any
# heading is reported. A doc comment whose extra lines sit under a made-up
# "# Notes" heading is reported too, whether the heading comes before or after
# "# Errors". So is prose under "# Examples". A short doc comment is not
# reported, and neither are lines under "# Errors" or example code with no
# heading before it. Run it from the repository root:
#
#     sh scripts/tests/test-check-doc-length.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-comments.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q .
failures=0

cat >long.rs <<'RS'
/// Finds the user-files folder and the roster folder in the contents of the
/// shared `profile/profile.properties` and, if given, one computer's own
/// `profile/<computer ID>/profile.properties`.
///
/// An older profile has only one `profile.properties`, which holds no
/// folder settings. To read an older profile, pass empty contents and
/// `None`.
pub fn find() {}
RS
cat >example.rs <<'RS'
/// Reads a profile.
///
/// ```
/// let lines = "in example code";
/// let are = "not counted";
/// let even = "with no heading before them";
/// # let hidden = "and a hidden line is not a heading";
/// ```
pub fn read() {}
RS
cat >notes.rs <<'RS'
/// Reads a profile.
///
/// # Notes
///
/// A section that is not a standard rustdoc section still counts, so these
/// lines take the text past the limit, the way a long explanation would.
pub fn notes() {}
RS
cat >after.rs <<'RS'
/// Reads a profile.
///
/// # Errors
///
/// Never.
///
/// # Notes
///
/// A made-up section after a standard one counts as well, so these lines
/// take the text past the limit.
pub fn after() {}
RS
cat >prose.rs <<'RS'
/// Reads a profile.
///
/// # Examples
///
/// Prose under Examples is text, not example code, so it counts. These
/// lines take the text past the limit, the way a long explanation would,
/// even with no other section around them.
pub fn prose() {}
RS
cat >short.rs <<'RS'
/// Finds the user-files and roster folders from the shared
/// `profile.properties` and an optional per-computer `profile.properties`.
///
/// For an older profile, pass empty contents and `None`.
///
/// # Errors
///
/// Returns an error if either file is not a valid properties file. The
/// lines under a heading are not counted.
///
/// ```
/// let lines = "in example code";
/// let are = "not counted either";
/// ```
pub fn find() {}
RS
git add .

got=$(sh "$script" long.rs 2>/dev/null)
want='long.rs:1: a doc comment of 6 lines   <- longer than 3 lines; say what the item is for in a sentence'
if [ "$got" != "$want" ]; then
    echo "FAIL: the long doc comment"
    echo "expected: $want"
    echo "got: $got"
    failures=$((failures + 1))
fi

got=$(sh "$script" notes.rs 2>/dev/null)
want='notes.rs:1: a doc comment of 4 lines   <- longer than 3 lines; say what the item is for in a sentence'
if [ "$got" != "$want" ]; then
    echo "FAIL: a made-up heading ended the counted text"
    echo "expected: $want"
    echo "got: $got"
    failures=$((failures + 1))
fi

for file in after.rs prose.rs; do
    if ! sh "$script" "$file" 2>/dev/null | grep -q "^$file:1: a doc comment of"; then
        echo "FAIL: $file was not reported"
        failures=$((failures + 1))
    fi
done

if ! sh "$script" short.rs example.rs >/dev/null 2>&1; then
    echo "FAIL: a short doc comment, or one with example code, was refused"
    failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || exit 1
echo "test-check-doc-length: ok"
