#!/bin/sh
# Tests scripts/write-review-brief.py on a throwaway repository. The test copies
# docs/process/review.md into that repository. The test also copies the scripts
# that write a brief. Run the test from the top folder of your clone:
#
#     sh scripts/tests/test-write-review-brief.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR
unset CLAUDE_CODE_CHILD_SESSION SKIP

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

# Runs the script. If the script reports an error, the test fails. The test
# saves the brief and the message for the reviewer in the folder $out.
brief() {
    python3 scripts/write-review-brief.py "$@" --out "$out/brief.md" >"$out/message" 2>&1 && return
    said=$(cat "$out/message")
    fail "$*: $said"
}

has() { grep -qF -e "$1" "$out/$2" || fail "$2 has no \"$1\""; }
lacks() { if grep -qF -e "$1" "$out/$2"; then fail "$2 has \"$1\""; fi; }

# Fails if the brief still holds a blank from docs/process/review.md.
no_blank() {
    for blank in "[the commit" "[the files" "[the tree's" "[one line" "[the result" "[the path" "[any further" "[If the" "[The git" "[what the" "[If no" "[the passages" "[the changed assertions" "[the new types" "[the rejected"; do
        lacks "$blank" brief.md
    done
}

cd "$repo" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.invalid
git config dispatchr.agent false
mkdir -p docs/process scripts
cp "$root/docs/process/review.md" docs/process
cp "$root/scripts/write-review-brief.py" "$root/scripts/changed-assertions.py" scripts
cp "$root/scripts/check-repeated-names.py" "$root/scripts/find-shipping-files.py" scripts
cp "$root/scripts/run-for-agents.sh" "$root/scripts/run-checks.sh" scripts
echo "# No file is protected." >docs/process/protected-files.txt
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
echo "The plan" >"$out/plan.md"
echo "The private words" >"$out/terms.md"
echo "The report of the first round" >"$out/report-1"
echo "The report of the last round" >"$out/report-2"
echo "The decision about each open finding" >"$out/call"
echo "Comment read: every sentence passes (tree $tree)" >"$out/passed"
printf '> The cars are\n> moved.\nWhich cars?\n\nComment read: changes needed (tree %s)\n' "$tree" >"$out/marked"
printf '> The cars are moved.\n\nDecision: rebuilt, because the sentence did not name the cars.\n' >"$out/decisions"

brief change --type "a note" --comment-read "$out/marked" --comment-read "$out/passed" --comment-decisions "$out/decisions" \
    --message "$out/commit" --source "$out/words" --note "$out/plan.md" --private-terms "$out/terms.md"
no_blank
has "changes needed (tree $tree), with the report in \`$out/marked\`" brief.md
has "every sentence passes (tree $tree), with the report in \`$out/passed\`" brief.md
has "names a report" brief.md
lacks "$by_agent" brief.md
lacks "treat the work as an AI agent's" brief.md
lacks "Question every entry" brief.md
lacks "Types that may repeat" brief.md
lacks "Compare each type on the list" brief.md
lacks "Passages about the subject of the work" brief.md
has "Search the project's Markdown files yourself" brief.md
has "$opening" brief.md
has "git diff $base $tree" brief.md
has "$out/commit" brief.md
has "compared with $base" brief.md
has "a stop is never refused" brief.md
has "$out/plan.md" brief.md
has "$out/terms.md" brief.md
has "$opening Your whole brief is the file $out/brief.md." message
has "Choose the reviewer's model yourself." message
lacks "Choose the reviewer's model" brief.md
has "Run every command from the folder \`$(pwd)\`." brief.md
head -n 1 "$out/message" >"$out/first"
has "Your whole brief is the file" first

# A full reviewer must not get the decisions, because they hold the author's
# reasons.
lacks "did not name the cars" brief.md

# A report that marks sentences has to quote them, and the author has to give a
# decision for each quoted sentence.
printf 'Line 3 is unclear.\n\nComment read: changes needed (tree %s)\n' "$tree" >"$out/unquoted"
printf '> The cars are moved.\nThe cars are fine.\n' >"$out/undecided"
printf '> Another sentence.\nDecision: rebuilt.\n' >"$out/elsewhere"
printf '> The cars are moved.\nDecision:\n' >"$out/empty-decision"
refused() {
    words=$1
    shift
    said=$(python3 scripts/write-review-brief.py change --type x "$@" --out "$out/refused.md" 2>&1) &&
        fail "The script accepted $*"
    case $said in
    *"$words"*) ;;
    *) fail "The script refused $*. Its message should hold \"$words\". The script printed: $said" ;;
    esac
}
refused "quotes no sentence" --comment-read "$out/unquoted" --comment-decisions "$out/decisions"
refused "--comment-decisions" --comment-read "$out/marked"
for decisions in undecided elsewhere empty-decision; do
    refused "The cars are moved." --comment-read "$out/marked" --comment-decisions "$out/$decisions"
done

# A line that holds only ">" ends a quote, so two sentences need two decisions.
printf '> The cars are moved.\n>\n> The trains are late.\n\nComment read: changes needed (tree %s)\n' "$tree" >"$out/two"
printf '> The cars are moved. The trains are late.\nDecision: rebuilt.\n' >"$out/joined"
printf '> The cars are moved.\nDecision: rebuilt.\n> The trains are late.\nDecision: kept.\n' >"$out/both"
refused "The trains are late." --comment-read "$out/two" --comment-decisions "$out/joined"
brief change --type "a note" --comment-read "$out/two" --comment-read "$out/marked" --comment-decisions "$out/both"
refused "The trains are late." --comment-read "$out/marked" --comment-read "$out/two" --comment-decisions "$out/decisions"

# If an option names a file that does not exist, the script writes no brief.
for option in --message --source --note --private-terms --index; do
    refused "$out/no-such-file is not a file" --comment-read "$out/passed" "$option" "$out/no-such-file"
    refused "$out is not a file" --comment-read "$out/passed" "$option" "$out"
done
refused "$out/no-such-file is not a file" --comment-read "$out/passed" --report "$out/no-such-file" --after-last-round "$base" "$out/call"
refused "$out/no-such-file is not a file" --comment-read "$out/passed" --report "$out/report-1" --after-last-round "$base" "$out/no-such-file"
refused "together" --comment-read "$out/passed" --after-last-round "$base" "$out/call"
refused "together" --comment-read "$out/passed" --report "$out/report-1"
said=$(python3 scripts/write-review-brief.py file no-such-file --type "a plan" --out "$out/refused.md" 2>&1) &&
    fail "The script wrote a brief for a file that does not exist: $said"

[ ! -e "$out/refused.md" ] || fail "The script refused an option and still wrote a brief"

# The script works only in the top folder of its own clone.
for folder in docs "$root"; do
    said=$(cd "$folder" && python3 "$repo/scripts/write-review-brief.py" change --type x --comment-read "$out/passed" --out "$out/refused.md" 2>&1) &&
        fail "The script wrote a brief in the folder $folder"
    case $said in
    *"the clone in $(pwd -P)"*) ;;
    *) fail "The script does not name its own clone. The script printed: $said" ;;
    esac
done

# The author explains the change in the description, so a full reviewer must not
# get it.
said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --description "$out/words" --out "$out/unwritten.md" 2>&1) &&
    fail "The script gave the description to a full reviewer: $said"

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

# The brief lists each changed assertion and each new skipped test.
lacks "Tests that may be weaker now" brief.md
mkdir tests
printf 'def test_stop():\n    assert speed == 0\n' >tests/test_stop.py
echo "speed = 0" >train.py
git add tests train.py
before=$(git write-tree)
printf '@unittest.skip("slow")\ndef test_stop():\n    assert speed\n' >tests/test_stop.py
echo "speed = 1" >train.py
cp .git/index "$out/index"
GIT_INDEX_FILE="$out/index" git add tests train.py
brief change --type "a test" --comment-read "$out/passed" --base "$before" --index "$out/index"
no_blank
has "Tests that may be weaker now" brief.md
has "- \`tests/test_stop.py\`: \`assert speed == 0\`" brief.md
has "- \`tests/test_stop.py\`: \`@unittest.skip(\"slow\")\`" brief.md
grep -qxF "### New skipped tests" "$out/brief.md" || fail "brief.md has no heading for the skipped tests"
has "For each assertion on the list" brief.md

# The brief lists a changed assertion even if the change edits only a test.
git add train.py tests
before=$(git write-tree)
echo "assert speed is None" >tests/test_stop.py
GIT_INDEX_FILE="$out/index" git add tests train.py
brief change --type "a test" --comment-read "$out/passed" --base "$before" --index "$out/index"
has "- \`tests/test_stop.py\`: \`assert speed\`" brief.md
git rm -rqf --cached tests train.py
rm -r tests train.py

# The brief lists a new type. Below it, the brief lists the types that share
# names with the new type.
mkdir -p crates/cars/src
printf '[package]\nname = "cars"\n' >crates/cars/Cargo.toml
echo "pub enum RecordType { Place, Car, Locomotive }" >crates/cars/src/lib.rs
git add crates
before=$(git write-tree)
echo "pub enum ItemType { Car, Locomotive, DccOnly }" >>crates/cars/src/lib.rs
git add crates
brief change --type "code" --comment-read "$out/passed" --base "$before"
no_blank
has "Compare each type on the list" brief.md
has "- \`crates/cars/src/lib.rs:2\`: the enum \`cars::ItemType\`" brief.md
has "  - \`crates/cars/src/lib.rs:1\`: the enum \`cars::RecordType\` shares Car, Locomotive" brief.md
git rm -rqf crates

# The brief lists the findings that the owner rejected before. If the list is
# empty, the brief leaves the list out. If the change under review adds an
# entry, the brief leaves that entry out.
rejected=docs/process/rejected-findings.md
lacks "rejected before" brief.md
printf '# Findings\n\nHow to add an entry.\n\n## The list\n' >"$rejected"
git add "$rejected"
empty=$(git write-tree)
printf '\n- **Short names.** The reviewers wanted longer names.\n' >>"$rejected"
git add "$rejected"
listed=$(git write-tree)
brief change --type "a list" --comment-read "$out/passed" --base "$empty"
no_blank
lacks "Short names" brief.md
lacks "rejected before" brief.md
lacks "If the work has one of the problems on that list" brief.md
printf -- '- **Long names.** The reviewers wanted shorter names.\n' >>"$rejected"
git add "$rejected"
brief change --type "a list" --comment-read "$out/passed" --base "$listed"
no_blank
has "Findings that the owner rejected before" brief.md
has "If the work has one of the problems on that list" brief.md
grep -qxF -e "- **Short names.** The reviewers wanted longer names." "$out/brief.md" || fail "brief.md does not list the rejected finding"
lacks "Long names" brief.md
lacks "How to add an entry" brief.md
echo "Another page" >"$rejected"
git add "$rejected"
refused 'must have the heading "## The list"' --comment-read "$out/passed" --base "$(git write-tree)"
git rm -qf --cached "$rejected"
rm "$rejected"

# If a change adds text to CODE_QUALITY.md or CONTRIBUTING.md, the brief quotes
# the rule about such pages and asks whether a person who uses no LLM needs the
# text.
question="Would a person who uses no LLM need this?"
lacks "$question" brief.md
cat >CONTRIBUTING.md <<'END'
- **Short lines.** Wrap each line.
- **Write for people.** LLM-specific instructions go in
  LLM-specific files.

Another paragraph.
END
printf 'Keep each\nfunction small.\n' >CODE_QUALITY.md
git add CONTRIBUTING.md CODE_QUALITY.md
pages=$(git write-tree)
# These two settings change what `git diff` prints.
git config color.ui always
git config diff.external true
for page in CODE_QUALITY.md CONTRIBUTING.md; do
    printf '\nSay each sentence aloud.\n' >>"$page"
    git add "$page"
    brief change --type "a rule" --comment-read "$out/passed" --base "$pages"
    no_blank
    has "$question" brief.md
    has "> - **Write for people.** LLM-specific instructions go in" brief.md
    has ">   LLM-specific files." brief.md
    lacks "> - **Short lines.**" brief.md
    lacks "> Another paragraph." brief.md
    has "git diff $pages $(git write-tree) -- CODE_QUALITY.md CONTRIBUTING.md" brief.md
    git read-tree "$pages"
    git checkout-index -f "$page"
done

git config --unset color.ui
git config --unset diff.external

# If a change only deletes text, moves a line break, or edits a file such as
# notes.md, the brief leaves the question out.
for text in 'Keep each' 'Keep each function\nsmall.'; do
    printf '%b\n' "$text" >CODE_QUALITY.md
    echo "Another line" >>notes.md
    git add CODE_QUALITY.md notes.md
    brief change --type "a rule" --comment-read "$out/passed" --base "$pages"
    lacks "$question" brief.md
done

# If a change deletes or rewords the rule, the script stops and names the
# constant to change. After its author changes the constant, the brief quotes
# the new rule.
echo "- **Short lines.** Wrap each line." >CONTRIBUTING.md
git add CONTRIBUTING.md
refused "RULE_ABOUT_LLM_FILES" --comment-read "$out/passed" --base "$pages"
echo "- Rules for agents go in AGENTS.md." >CONTRIBUTING.md
git add CONTRIBUTING.md
refused "RULE_ABOUT_LLM_FILES" --comment-read "$out/passed" --base "$pages"
sed -i.old 's/^RULE_ABOUT_LLM_FILES = .*/RULE_ABOUT_LLM_FILES = "Rules for agents go in AGENTS.md"/' scripts/write-review-brief.py
brief change --type "a rule" --comment-read "$out/passed" --base "$pages"
has "> - Rules for agents go in AGENTS.md." brief.md
cp "$root/scripts/write-review-brief.py" scripts
git rm -qf --cached CONTRIBUTING.md CODE_QUALITY.md
rm CONTRIBUTING.md CODE_QUALITY.md
git checkout -q "$base" -- notes.md
echo two >>notes.md
git add notes.md

# If changed-assertions.py fails, write-review-brief.py shows the error and
# writes no brief.
echo 'raise SystemExit("ast_grep_py is missing")' >scripts/changed-assertions.py
rm "$out/brief.md"
if python3 scripts/write-review-brief.py change --type "a test" --comment-read "$out/passed" --out "$out/brief.md" >"$out/message" 2>&1; then
    fail "The script wrote a brief without the list of weaker tests"
fi

has "ast_grep_py is missing" message
has "pip install -r tools/requirements-dev.txt" message
cp "$root/scripts/changed-assertions.py" scripts

brief change --type "a note" --comment-read "$out/passed" --report "$out/report-1" --report "$out/report-2" --after-last-round "$base" "$out/call"
has "the check after the last round" brief.md
has "$opening" brief.md
has "\`$out/report-1\`, \`$out/report-2\`" brief.md
has "about the tree $base" brief.md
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

echo "Add a second line to the notes" >"$out/message-1"
printf 'Sort the notes\n\n[what the first command prints] is not a blank here.\n' >"$out/message-2"
echo "This pull request adds a line to the notes." >"$out/description"

brief comments --message "$out/message-1" --message "$out/message-2" --description "$out/description"
has "Run every command from the folder \`$(pwd)\`." brief.md
has "Add a second line to the notes" brief.md
has "Sort the notes" brief.md
has "[what the first command prints] is not a blank here." brief.md
has "This pull request adds a line to the notes." brief.md
lacks "[the commit messages and the description" brief.md
# Each heading and each closing fence has to stand on a line of its own.
[ "$(grep -cx "Commit message:" "$out/brief.md")" -eq 2 ] || fail "brief.md has a heading in the middle of a line"
[ "$(grep -cx "~~~~" "$out/brief.md")" -eq 3 ] || fail "brief.md has a closing fence with words after it"

# Runs the comments command. The command has to stop, print the words in $1, and
# write no brief.
refused() {
    words=$1
    shift
    said=$(python3 scripts/write-review-brief.py comments "$@" --out "$out/unwritten.md" 2>&1) &&
        fail "comments $*: the script did not stop: $said"
    echo "$said" >"$out/message"
    has "$words" message
    [ ! -e "$out/unwritten.md" ] || fail "comments $*: the script wrote a brief"
}

refused "add --message" --no-description
refused "add --no-description" --message "$out/message-1"
refused "not allowed with" --message "$out/message-1" --description "$out/description" --no-description
: >"$out/empty-text"
refused "is empty" --message "$out/empty-text" --no-description
refused "is empty" --message "$out/message-1" --description "$out/empty-text"
refused "is not a file" --message "$out/missing" --no-description
refused "is not a file" --message "$out/message-1" --no-description --index "$out/missing"

brief comments --message "$out/message-1" --no-description
no_blank
has "changed passages of the documents" brief.md
lacks "These are the comments and messages of some code" brief.md
lacks "$opening" brief.md
lacks "$opening" message

echo "# A comment." >run.sh
git add run.sh
brief comments --since "$tree" --message "$out/message-1" --no-description
no_blank
has "These are the comments and messages of some code" brief.md
has "$tree" brief.md

rm "$out/brief.md"
brief comments --since "$tree" --message "$out/message-1" --no-description --dry-run
has "These are the comments and messages of some code" message
[ ! -e "$out/brief.md" ] || fail "--dry-run writes the brief"

# Here only a commit message was rebuilt. No file changed after the first read.
staged=$(git write-tree)
brief comments --since "$staged" --message "$out/message-1" --no-description
has "Add a second line to the notes" brief.md
lacks "These are the comments and messages of some code" brief.md
lacks "changed passages of the documents" brief.md

git commit -q -m staged
refused "git add" --message "$out/message-1" --no-description

echo "# Another comment." >>run.sh
git add run.sh
brief change --type "a note" --comment-read "$out/passed"
has "run \`sh scripts/run-checks.sh\`" message

git config dispatchr.agent true
# The checks have not passed on the staged files, so an agent gets no brief.
said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --passages none --out "$out/unwritten.md" 2>&1) &&
    fail "The script wrote a full brief for an agent before the checks passed: $said"
echo "$said" >"$out/message"
has "run \`sh scripts/run-checks.sh\`" message
refused "run \`sh scripts/run-checks.sh\`" --message "$out/message-1" --no-description
cp "$(git rev-parse --git-path index)" "$out/other-index"
refused "$(git write-tree)" --message "$out/message-1" --no-description --index "$out/other-index"

git stash -q
refused "git add" --message "$out/message-1" --no-description
git stash pop -q --index

git add .
without_hooks=$(git write-tree)
cat >.pre-commit-config.yaml <<'END'
repos:
  - repo: local
    hooks:
      - {id: files, name: files, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: compiler, alias: slow, name: compiler, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: boiler, alias: rust-steps, name: boiler, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: engine, alias: program-tests, name: engine, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: turntable, alias: mutation-tests, name: turntable, language: unsupported, entry: "true", pass_filenames: false, always_run: true, stages: [manual]}
      - {id: summary, name: summary, language: unsupported, entry: grep -q Add, stages: [commit-msg]}
END
git add .
sh "$root/scripts/run-checks.sh" >"$out/checks.txt" 2>&1 || fail "run-checks.sh failed: $(cat "$out/checks.txt")"
said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --passages none --message "$out/no-such-file" --out "$out/unwritten.md" 2>&1)
echo "$said" >"$out/message"
has "$out/no-such-file is not a file" message
lacks "Traceback" message
brief comments --message "$out/message-1" --no-description
refused "summary" --message "$out/message-1" --message "$out/message-2" --no-description
said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --passages none --message "$out/message-2" --out "$out/unwritten.md" 2>&1) &&
    fail "A check refused the commit message, but the script still wrote a full brief for an agent: $said"

echo '- notes.md: "one"' >"$out/passages"
echo '- docs/process/review.md: "[The git command that shows the entries. If the"' >>"$out/passages"
brief change --type "a note" --comment-read "$out/passed" --message "$out/commit" --passages "$out/passages"
has "[The git command that shows the entries" brief.md
has "the commit message in \`$out/commit\`. Run every command from the folder \`$(pwd)\`. $by_agent" brief.md
has '- notes.md: "one"' brief.md

# For an agent, the script prints how many rounds of review the change needs. A
# change to run.sh needs three rounds. A change to only .pre-commit-config.yaml
# needs one round. The brief has to give that number, or the reviewer may ask
# for more rounds.
has "needs three rounds of review because of these files:" message
has "  run.sh" message
lacks "one round of review" brief.md
brief change --type "a note" --comment-read "$out/passed" --passages none --base "$without_hooks"
has "gets one round of review (requirement PROJ-6)" message
has "$by_agent This change is only process work" brief.md
has "Search the project's Markdown files yourself" brief.md
brief change --type "a note" --comment-read "$out/passed" --passages none --report "$out/report-1" --after-last-round "$base" "$out/call"
lacks "three rounds of review" message
brief file notes.md --type "a plan" --passages none
no_blank
has "the file \`notes.md\`. Run every command from the folder \`$(pwd)\`. $by_agent" brief.md
has "Passages about the subject of the work:** none" brief.md

said=$(python3 scripts/write-review-brief.py file notes.md --type "a plan" --out "$out/unwritten.md" 2>&1) &&
    fail "An agent left out --passages, and the script did not report it: $said"
echo "$said" >"$out/message"
has "--passages" message
: >"$out/empty"
for passages in "$out/empty" "$out/missing"; do
    said=$(python3 scripts/write-review-brief.py file notes.md --type "a plan" --passages "$passages" --out "$out/unwritten.md" 2>&1) &&
        fail "\"$passages\" holds no list, but the script accepted it: $said"
done

[ ! -e "$out/unwritten.md" ] || fail "The script wrote a brief without a list of passages"

git config dispatchr.agent maybe
said=$(python3 scripts/write-review-brief.py file notes.md --type "a plan" --out "$out/unwritten.md" 2>&1) &&
    fail "Git cannot read dispatchr.agent as true or false, and the script did not report it: $said"
echo "$said" >"$out/message"
has "dispatchr.agent" message
[ ! -e "$out/unwritten.md" ] || fail "The script wrote a brief without knowing who did the work"

git config dispatchr.agent false
CLAUDE_CODE_CHILD_SESSION=1 brief file notes.md --type "a plan" --passages none
has "the file \`notes.md\`. Run every command from the folder \`$(pwd)\`. $by_agent" brief.md
CLAUDE_CODE_CHILD_SESSION=0 brief file notes.md --type "a plan"
lacks "$by_agent" brief.md

said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --report "$out/report-1" --after-last-round "$base" --out "$out/brief.md" 2>&1) &&
    fail "--after-last-round needs two values. The test gave it only one, and the script did not report an error: $said"

said=$(python3 scripts/write-review-brief.py change --type "two
lines" --comment-read "$out/passed" --out "$out/brief.md" 2>&1) && fail "The script accepted a --type with two lines in it: $said"

for report in "Comment read: changes needed (tree $tree)" "$out/words"; do
    said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$report" --out "$out/brief.md" 2>&1) &&
        fail "The script accepted --comment-read \"$report\", which is not the report of a comment read: $said"
done

sed -i.old 's/\[one line, for example/[a line, for example/' docs/process/review.md
said=$(python3 scripts/write-review-brief.py change --type x --comment-read "$out/passed" --out "$out/brief.md" 2>&1) &&
    fail "Someone reworded a blank in review.md, and the script did not report it: $said"

[ "$failures" -eq 0 ] || exit 1
echo "test-write-review-brief: ok"
