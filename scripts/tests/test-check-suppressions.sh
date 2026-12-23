#!/bin/sh
# Tests scripts/check-suppressions.sh on a throwaway repository. The script must
# report each Ruff (https://docs.astral.sh/ruff/) "# noqa" comment that gives no
# reason. Some of those comments cover one line, and some cover a whole file. A
# reason has at least three words. The reason can follow the rule codes, as in
# "# noqa: E501 the address is long". It can also be a comment on the line
# above. This test also writes "type: ignore" and "eslint-disable" comments. The
# script must skip them. When the script gets file names, it reads only those
# files. Run it from the repository root:
#
#     sh scripts/tests/test-check-suppressions.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-suppressions.sh"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q .
failures=0

cat >example.py <<'PY'
import os  # noqa: F401
import sys  # noqa: F401 - loaded for its side effect on the path
# The argument list comes from a fixed table, never from a user.
run = os.system  # noqa: S605
# ----------------------------------------------------------------
call = os.popen  # noqa: S605
# see above
wide = 1  # noqa: E501
short = 2  # noqa: E501 x
pair = 3  # noqa: E501, F841 kept so a caller can read it
codes = 4  # noqa: E501 E731
blanket = 5  # noqa
value = os.sep  # type: ignore[attr-defined]
# ruff: noqa: E501
# ruff: noqa: E741 - the protocol's own one-letter field names
PY
cat >example.js <<'JS'
// eslint-disable-next-line no-console
console.log("a");
JS
cat >other.py <<'PY'
import json  # noqa: F401
PY
git add .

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

note='   <- say why this warning is switched off'
in_example="example.py:1: import os  # noqa: F401$note
example.py:6: call = os.popen  # noqa: S605$note
example.py:8: wide = 1  # noqa: E501$note
example.py:9: short = 2  # noqa: E501 x$note
example.py:11: codes = 4  # noqa: E501 E731$note
example.py:12: blanket = 5  # noqa$note
example.py:14: # ruff: noqa: E501$note"

expect "every tracked Python file" "$in_example
other.py:1: import json  # noqa: F401$note"
expect "only the files named" "$in_example" example.py

pointer=$(sh "$script" 2>&1 >/dev/null)
case $pointer in
*'(docs/process/checks.md)'*) ;;
*)
    echo "FAIL: the failure message does not point to the rule: $pointer"
    failures=$((failures + 1))
    ;;
esac

[ "$failures" -eq 0 ] || exit 1
echo "test-check-suppressions: ok"
