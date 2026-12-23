#!/bin/sh
# Tests the doc comment length limit in scripts/check-comments.sh on a throwaway
# repository. These must be reported:
#
# - six lines of text before any heading
# - extra lines under a made-up "# Notes" heading
# - extra lines under a "# Notes" heading that comes after "# Errors"
# - prose under "# Examples"
# - ordinary text after a "TODO:" paragraph
# - long text under a heading that comes right after a "TODO:" line
# - long text below example code that comes right after a "TODO:" line
#
# These must pass:
#
# - a short doc comment
# - lines under "# Errors"
# - example code with no heading before it
# - a long paragraph that starts with "TODO:"
#
# Run the test from the repository root:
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
cat >todo.rs <<'RS'
/// Reads a profile.
///
/// TODO: read the profiles that older versions of JMRI saved. Until then,
/// people have to open an older profile in JMRI and save it again. Many clubs
/// never update the computer beside their layout. The profile on that computer
/// may be years old.
pub fn todo() {}
RS
cat >todo_heading.rs <<'RS'
/// Reads a profile.
///
/// TODO: read older profiles.
/// # Notes
/// The TODO paragraph stops at the heading above. The script counts every line
/// of this section. The section is too long, and the script must report the
/// whole doc comment.
pub fn todo_heading() {}
RS
sed 's/# Notes/# Examples/' todo_heading.rs >todo_examples.rs
cat >todo_example.rs <<'RS'
/// Reads a profile.
///
/// TODO: read older profiles.
/// ```
/// read();
/// ```
/// The TODO paragraph stops at the example code above. The script counts every
/// line of this paragraph. The paragraph is too long, and the script must
/// report the whole doc comment.
pub fn todo_example() {}
RS
cat >after_todo.rs <<'RS'
/// Reads a profile.
///
/// TODO: read older profiles.
///
/// The TODO paragraph stops at the blank line above. The script counts every
/// line of this paragraph. The paragraph is too long, and the script must
/// report the whole doc comment.
pub fn after_todo() {}
RS
git add .

got=$(sh "$script" long.rs 2>/dev/null)
want='long.rs:1: a doc comment of 6 lines   <- longer than 3 lines; describe what the item does in one sentence'
if [ "$got" != "$want" ]; then
    echo "FAIL: the long doc comment"
    echo "expected: $want"
    echo "got: $got"
    failures=$((failures + 1))
fi

got=$(sh "$script" notes.rs 2>/dev/null)
want='notes.rs:1: a doc comment of 4 lines   <- longer than 3 lines; describe what the item does in one sentence'
if [ "$got" != "$want" ]; then
    echo "FAIL: a made-up heading ended the counted text"
    echo "expected: $want"
    echo "got: $got"
    failures=$((failures + 1))
fi

for file in after.rs prose.rs after_todo.rs todo_heading.rs todo_examples.rs todo_example.rs; do
    if ! sh "$script" "$file" 2>/dev/null | grep -q "^$file:1: a doc comment of"; then
        echo "FAIL: $file was not reported"
        failures=$((failures + 1))
    fi
done

if ! sh "$script" short.rs example.rs todo.rs >/dev/null 2>&1; then
    echo "FAIL: the script refused short.rs, example.rs, or todo.rs; all three should pass"
    failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || exit 1
echo "test-check-doc-length: ok"
