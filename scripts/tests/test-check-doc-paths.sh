#!/bin/sh
# Tests scripts/check-doc-paths.py on a throwaway repository holding a good and
# a broken reference of each form it reads:
#
#   - a backticked path in a guide;
#   - a path and a glob in a workflow;
#   - a heading cited as ("Heading"), as ", under "Heading"", and as
#     "under "Heading" in FILE.md", in Markdown, in a shell comment, and in a
#     Rust comment that breaks across lines.
#
# It also holds a backticked path to a file that exists but is not tracked, and
# a README.md in a subfolder beside the root one, which a file in that subfolder
# must reach first, as a Markdown link would. A broken reference in the check
# scripts' own tests is test data, and is left alone. Files are read from disk,
# so a fix counts before it is staged, and a guide git does not track is
# reported.
# Run it from the repository root:
#
#     sh scripts/tests/test-check-doc-paths.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-doc-paths.py"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q -b main .
mkdir -p .github/workflows docs/process notes scripts/tests src

cat >AGENTS.md <<'MD'
# Agents

Run `scripts/tool.sh`, not `scripts/missing.sh`; see `notes/draft.txt`.
MD
cat >CLAUDE.md <<'MD'
# Claude Code

Brings in AGENTS.md.
MD
cat >CONTRIBUTING.md <<'MD'
# Contributing

## Rules

## Getting set up
MD
cat >CODE_QUALITY.md <<'MD'
# Code quality

Good: CONTRIBUTING.md ("Rules").
Broken: CONTRIBUTING.md ("Nope").
Good: CONTRIBUTING.md, under "Rules".
Broken: CONTRIBUTING.md, under "Gone".
Good: under "Rules" in CONTRIBUTING.md.
Broken: see "Absent" in CONTRIBUTING.md.
MD
cat >docs/process/checks.md <<'MD'
# Checks

Run `scripts/nowhere.sh`.
MD
cat >README.md <<'MD'
# Project
MD
cat >docs/README.md <<'MD'
# Docs
MD
cat >docs/guide.md <<'MD'
# Guide

Beside: README.md ("Docs").
From the root: CONTRIBUTING.md ("Rules").
Broken beside: README.md ("Project").
MD
cat >scripts/tool.sh <<'SH'
#!/bin/sh
# The rule is in CONTRIBUTING.md, under
# "Getting set up".
# Also GHOST.md ("Any").
SH
cat >scripts/tests/test-tool.sh <<'SH'
# Writes CONTRIBUTING.md ("Missing on purpose") into a throwaway repository.
SH
cat >src/lib.rs <<'RS'
// See CONTRIBUTING.md ("Getting
// set up").
// And CONTRIBUTING.md ("Lost").
pub fn f() {}
RS
cat >.github/workflows/ci.yml <<'YML'
jobs:
  check:
    steps:
      - run: sh scripts/tool.sh && sh scripts/gone.sh && ls scripts/*.sh scripts/*.py
YML
git add .
echo draft >notes/draft.txt

# shellcheck disable=SC2016 # the backticks are Markdown, not the shell's
untracked='is not tracked by git; `git add` it if it belongs in the repository, or fix the name'
expected="AGENTS.md: \`notes/draft.txt\` $untracked
AGENTS.md: \`scripts/missing.sh\` $untracked
docs/process/checks.md: \`scripts/nowhere.sh\` $untracked
.github/workflows/ci.yml: \`scripts/*.py\` matches no file git tracks
.github/workflows/ci.yml: \`scripts/gone.sh\` $untracked
CODE_QUALITY.md:4: CONTRIBUTING.md has no heading \"Nope\"
CODE_QUALITY.md:6: CONTRIBUTING.md has no heading \"Gone\"
CODE_QUALITY.md:8: CONTRIBUTING.md has no heading \"Absent\"
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\""

failures=0
expect() {
    name=$1
    want=$2
    actual=$(python3 "$script" 2>&1)
    status=$?
    if [ "$status" -ne 1 ] || [ "$actual" != "$want" ]; then
        echo "FAIL: $name (exit status $status)"
        echo "expected:"
        echo "$want"
        echo "got:"
        echo "$actual"
        failures=$((failures + 1))
    fi
}

expect "the staged files" "$expected"

# Files are read as they are on disk, so a fix counts before it is staged.
# shellcheck disable=SC2016 # the backticks are Markdown, not the shell's
echo 'Run `scripts/tool.sh`; see `notes/draft.txt`.' >>AGENTS.md
sed -i '3d' AGENTS.md
echo '## Nope' >>CONTRIBUTING.md
expect "with fixes not yet staged" "AGENTS.md: \`notes/draft.txt\` $untracked
docs/process/checks.md: \`scripts/nowhere.sh\` $untracked
.github/workflows/ci.yml: \`scripts/*.py\` matches no file git tracks
.github/workflows/ci.yml: \`scripts/gone.sh\` $untracked
CODE_QUALITY.md:6: CONTRIBUTING.md has no heading \"Gone\"
CODE_QUALITY.md:8: CONTRIBUTING.md has no heading \"Absent\"
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\""
git checkout -q AGENTS.md CONTRIBUTING.md

# A guide that git does not track is reported, and the script does not crash.
git rm -q --cached CODE_QUALITY.md
expect "a guide git does not track" "AGENTS.md: \`notes/draft.txt\` $untracked
AGENTS.md: \`scripts/missing.sh\` $untracked
CODE_QUALITY.md: this guide is missing, or not tracked by git; \`git add\` it
docs/process/checks.md: \`scripts/nowhere.sh\` $untracked
.github/workflows/ci.yml: \`scripts/*.py\` matches no file git tracks
.github/workflows/ci.yml: \`scripts/gone.sh\` $untracked
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\""

[ "$failures" -eq 0 ] || exit 1
echo "test-check-doc-paths: ok"
