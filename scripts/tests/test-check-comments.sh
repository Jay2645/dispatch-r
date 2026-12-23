#!/bin/sh
# Tests the emoji check in scripts/check-comments.sh on a throwaway repository.
# The script must report decorative symbols in comments. It reads Python
# (https://www.python.org/), Rust (https://www.rust-lang.org/), and JavaScript
# files (.js and .mjs). Decorative symbols are allowed in quoted strings. Some
# of our test strings contain "#" or "//", which look like the start of a
# comment. When the script gets file names, it reads only those files. The
# script needs a grep with the -P option. If there is none, it must print an
# error and fail. Run it from the repository root:
#
#     sh scripts/tests/test-check-comments.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-comments.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q .
failures=0

cat >a.py <<'PY'
# Done ✓
x = "# not a comment ✓"
y = 1  # arrow → here
z = "a # b"  # plain
w = "✓"  # plain
PY
cat >b.rs <<'RS'
// Sparkles ✨
pub const URL: &str = "http://example.invalid/✓";
pub fn f<'a>(x: &'a str) -> &'a str { x } // box ─ drawing
pub const C: char = '✓'; // plain
RS
cat >c.js <<'JS'
const s = "// ✓";
const t = `a`; // done ✅
JS
cat >d.mjs <<'JS'
export const u = 1; // tick ✓
JS
git add .

note='   <- emoji or decorative symbol in a comment; use plain words'
in_python="a.py:1:# Done ✓$note
a.py:3:y = 1  # arrow → here$note"
everywhere="$in_python
b.rs:1:// Sparkles ✨$note
b.rs:3:pub fn f<'a>(x: &'a str) -> &'a str { x } // box ─ drawing$note
c.js:2:const t = \`a\`; // done ✅$note
d.mjs:1:export const u = 1; // tick ✓$note"

expect() {
    name=$1
    want=$2
    shift 2
    got=$(sh "$script" "$@" 2>/dev/null)
    status=$?
    if [ "$status" -ne 1 ] || [ "$got" != "$want" ]; then
        echo "FAIL: $name (exit status $status)"
        echo "expected:"
        echo "$want"
        echo "got:"
        echo "$got"
        failures=$((failures + 1))
    fi
}

expect "every tracked file" "$everywhere"
expect "only the files named" "$in_python" a.py

# A stand-in for the grep on macOS or a minimal system, which refuses -P.
mkdir fake-bin
real_grep=$(command -v grep)
cat >fake-bin/grep <<SH
#!/bin/sh
for arg in "\$@"; do
    case \$arg in -*P*) echo "grep: invalid option -- 'P'" >&2; exit 2 ;; esac
done
exec "$real_grep" "\$@"
SH
chmod +x fake-bin/grep
said=$(PATH="$repo/fake-bin:$PATH" sh "$script" 2>&1)
status=$?
case $said in *"grep -P"*) mentioned=yes ;; *) mentioned=no ;; esac
if [ "$status" -ne 2 ] || [ "$mentioned" = no ]; then
    echo "FAIL: without grep -P, the exit status was $status. It must be 2, and the output must name grep -P. The output was:"
    echo "$said"
    failures=$((failures + 1))
fi

[ "$failures" -eq 0 ] || exit 1
echo "test-check-comments: ok"
