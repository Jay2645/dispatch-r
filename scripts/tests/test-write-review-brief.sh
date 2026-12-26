#!/bin/sh
# Tests scripts/write-review-brief.py on a throwaway repository that holds a
# copy of this repository's docs/process/review.md. Run the test from the
# repository root:
#
#     sh scripts/tests/test-write-review-brief.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR
unset CLAUDE_CODE_CHILD_SESSION

root=$(pwd)
# If PYTHONUNBUFFERED is set, this test cannot find messages that print in the
# wrong order.
unset PYTHONUNBUFFERED
repo=$(mktemp -d)
out=$(mktemp -d)
trap 'rm -rf "$repo" "$out"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

# Runs the script. If the script reports an error, the test fails. The test saves the
# brief and the message for the reviewer in the folder $out.
brief() {
    python3 "$root/scripts/write-review-brief.py" "$@" --out "$out/brief.md" >"$out/message" 2>&1 && return
    said=$(cat "$out/message")
    fail "$*: $said"
}

has() { grep -qF -e "$1" "$out/$2" || fail "$2 has no \"$1\""; }
lacks() { if grep -qF -e "$1" "$out/$2"; then fail "$2 has \"$1\""; fi; }

# Fails if the brief still holds a blank from docs/process/review.md.
no_blank() {
    for blank in "[the files" "[the tree's" "[one line" "[the result" "[the path" "[any further" "[If the" "[The git" "[what the" "[If no"; do
        lacks "$blank" brief.md
    done
}

cd "$repo" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.invalid
git config dispatchr.agent false
mkdir -p docs/process
cp "$root/docs/process/review.md" docs/process
echo one >notes.md
git add . && git commit -q -m base
base=$(git rev-parse HEAD)
echo two >>notes.md
git add notes.md
tree=$(git write-tree)
opening="You are reviewing work for the Dispatch-R project."
by_agent="An AI agent did this work."
echo "The owner's words: a stop is never refused." >"$out/words"
echo "Add a line" >"$out/commit"
echo "Comment read: every sentence passes (tree $tree)" >"$out/passed"
printf 'Which one?\n\nComment read: changes needed (tree %s)\n' "$tree" >"$out/marked"

brief change --type "a note" --comment-read "$out/marked" --comment-read "$out/passed" \
    --message "$out/commit" --source "$out/words" --note /tmp/plan.md --private-terms /tmp/terms.md
no_blank
has "changes needed (tree $tree), with the report in \`$out/marked\`" brief.md
has "every sentence passes (tree $tree), with the report in \`$out/passed\`" brief.md
has "names a report" brief.md
lacks "$by_agent" brief.md
lacks "treat the work as an AI agent's" brief.md
lacks "Question every entry" brief.md
has "$opening" brief.md
has "git diff $base $tree" brief.md
has "$out/commit" brief.md
has "compared with $base" brief.md
has "a stop is never refused" brief.md
has "/tmp/plan.md" brief.md
has "/tmp/terms.md" brief.md
has "$opening Your whole brief is the file $out/brief.md." message
has "Choose the reviewer's model yourself." message
lacks "Choose the reviewer's model" brief.md
head -n 1 "$out/message" >"$out/first"
has "Your whole brief is the file" first

brief change --type "a note" --comment-read "a person made this change without an LLM"
no_blank
lacks "private list of words" brief.md

cp .git/index "$out/index"
echo three >>notes.md
GIT_INDEX_FILE="$out/index" git add notes.md
stacked=$(GIT_INDEX_FILE="$out/index" git write-tree)
brief change --type "a note" --comment-read "$out/passed" --base "$tree" --index "$out/index"
has "git diff $tree $stacked" brief.md
has "GIT_INDEX_FILE=$out/index git" brief.md

mkdir scripts
echo '[[separate]]' >scripts/separate-types.toml
cp .git/index "$out/index"
GIT_INDEX_FILE="$out/index" git add scripts/separate-types.toml
listed=$(GIT_INDEX_FILE="$out/index" git write-tree)
brief change --type "a list" --comment-read "$out/passed" --index "$out/index"
no_blank
has "Question every entry" brief.md
has "git diff $base $listed -- scripts/separate-types.toml" brief.md

brief change --type "a note" --comment-read "$out/passed" --base "$listed" --index "$out/index"
lacks "Question every entry" brief.md

brief change --type "a note" --comment-read "$out/passed" --after-third "$out/report" "$base" "$out/call"
has "the check after the third round" brief.md
has "$out/report" brief.md
has "$out/call" brief.md
has "the file quotes the owner" brief.md
lacks "Those decisions are in" brief.md

brief file notes.md --type "a plan"
no_blank
has "$opening" brief.md
has "never committed" brief.md
lacks "Comment read" brief.md
lacks "Question every entry" brief.md
lacks "names a report" brief.md
has '"Escalate: REASON"' brief.md
has "Do not write a gate line (item 5)." brief.md
lacks "$by_agent" brief.md

brief comments
no_blank
has "changed passages of the documents" brief.md
lacks "These are the comments and messages of some code" brief.md
lacks "$opening" brief.md
lacks "$opening" message

echo "# A comment." >run.sh
git add run.sh
brief comments --since "$tree"
no_blank
has "These are the comments and messages of some code" brief.md
has "$tree" brief.md

rm "$out/brief.md"
brief comments --since "$tree" --dry-run
has "These are the comments and messages of some code" message
[ ! -e "$out/brief.md" ] || fail "--dry-run writes the brief"

git config dispatchr.agent true
brief change --type "a note" --comment-read "$out/passed" --message "$out/commit"
has "the commit message in \`$out/commit\`. $by_agent" brief.md
brief file notes.md --type "a plan"
has "the file \`notes.md\`. $by_agent" brief.md

git config dispatchr.agent maybe
said=$(python3 "$root/scripts/write-review-brief.py" file notes.md --type "a plan" --out "$out/unwritten.md" 2>&1) &&
    fail "Git cannot read dispatchr.agent as true or false, and the script did not report it: $said"
echo "$said" >"$out/message"
has "dispatchr.agent" message
[ ! -e "$out/unwritten.md" ] || fail "The script wrote a brief without knowing who did the work"

git config dispatchr.agent false
CLAUDE_CODE_CHILD_SESSION=1 brief file notes.md --type "a plan"
has "the file \`notes.md\`. $by_agent" brief.md
CLAUDE_CODE_CHILD_SESSION=0 brief file notes.md --type "a plan"
lacks "$by_agent" brief.md

said=$(python3 "$root/scripts/write-review-brief.py" change --type x --comment-read "$out/passed" --after-third "$out/report" "$base" --out "$out/brief.md" 2>&1) &&
    fail "--after-third needs three values. The test gave it only two, and the script did not report an error: $said"

said=$(python3 "$root/scripts/write-review-brief.py" change --type "two
lines" --comment-read "$out/passed" --out "$out/brief.md" 2>&1) && fail "The script accepted a --type with two lines in it: $said"

for report in "Comment read: changes needed (tree $tree)" "$out/words"; do
    said=$(python3 "$root/scripts/write-review-brief.py" change --type x --comment-read "$report" --out "$out/brief.md" 2>&1) &&
        fail "The script accepted --comment-read \"$report\", which is not the report of a comment read: $said"
done

sed -i.old 's/\[one line, for example/[a line, for example/' docs/process/review.md
said=$(python3 "$root/scripts/write-review-brief.py" change --type x --comment-read "$out/passed" --out "$out/brief.md" 2>&1) &&
    fail "Someone reworded a blank in review.md, and the script did not report it: $said"

[ "$failures" -eq 0 ] || exit 1
echo "test-write-review-brief: ok"
