#!/bin/sh
# Tests check-plain-text.sh on a file and on commit messages, in a throwaway
# repository. Run it from the repository root:
#
#     sh scripts/tests/test-check-plain-text.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

check=$(pwd)/scripts/check-plain-text.sh
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$repo" || exit 2
git init -q .
message=.git/COMMIT_EDITMSG

refused='Finish phase 2 of the roster
Follow docs/plans/roster.md
Session: https://claude.ai/code/session_example
See https://chatgpt.com/share/example
See https://chat.openai.com/share/example
# Phase 2: read the roster'

old_ifs=$IFS
IFS='
'
for line in $refused; do
    printf 'Read the roster\n\n%s\n' "$line" >"$message"
    said=$(sh "$check" --message "$message" 2>&1)
    [ $? -eq 1 ] || fail "the script returned the wrong exit status for a message with this line: $line"
    case $said in *"$line"*) ;; *) fail "does not print: $line" ;; esac

    echo "$line" >notes.md
    said=$(sh "$check" 2>&1)
    [ $? -eq 1 ] || fail "the script returned the wrong exit status for a file with this line: $line"
    case $said in *"notes.md:1:$line"*) ;; *) fail "the output must show the file name and line number before this text: $line" ;; esac
done
IFS=$old_ifs

# `git commit -v` adds the diff below this line, and git leaves it out of the
# commit.
cat >"$message" <<'END'
Read the roster

A locomotive can be picked from a list once the roster is read.

Co-Authored-By: Someone <someone@example.com>
# On branch roster
# ------------------------ >8 ------------------------
# Do not modify or remove the line above.
-Finish phase 2 of the roster
END
said=$(sh "$check" --message "$message" 2>&1) || fail "refuses a plain message: $said"

echo 'Sign in at https://claude.ai/ first.' >notes.md
said=$(sh "$check" 2>&1) || fail "refuses a plain file: $said"

sh "$check" --message missing >/dev/null 2>&1
[ $? -eq 2 ] || fail "does not exit 2 when the message file is missing"

[ "$failures" -eq 0 ] || exit 1
echo "test-check-plain-text: ok"
