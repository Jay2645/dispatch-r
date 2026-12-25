#!/bin/sh
# Tests scripts/check-doc-paths.py on a throwaway repository. The test writes one
# good example and one broken example of each of these:
#
#   - a path in backticks in a guide;
#   - a path and a glob in a workflow;
#   - each of the three ways to cite a heading in Markdown:
#       FILE.md ("Heading")
#       FILE.md, under "Heading"
#       under "Heading" in FILE.md
#   - a heading cited in a shell comment;
#   - a heading cited in a Rust (https://www.rust-lang.org/) comment that breaks
#     across lines.
#
# The test also writes two decision records. The second record cites sections by
# number, and each example line starts with "Good" or "Broken".
#
# One path names a file that exists but was never added to git. The test also
# writes a README.md in the root and another in a subfolder. When a file in the
# subfolder names README.md, the script must pick the README.md beside it. The
# tests of the check scripts hold broken examples on purpose, and the script
# must skip them. The script reads the files on disk. You can check a fix before
# you stage it. The script also reports a guide that was never added to git. Run
# this test from the repository root:
#
#     sh scripts/tests/test-check-doc-paths.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

script="$(pwd)/scripts/check-doc-paths.py"
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
cd "$repo" || exit 2
git init -q -b main .
mkdir -p .github/workflows docs/architecture docs/process notes scripts/tests src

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

## 3. Signals
MD
cat >docs/architecture/0001-storage.md <<'MD'
# 0001. Storage

## The decision

## 1. Reading

## 2. Saving

A section of another document: section 7 of the rules.
MD
cat >docs/architecture/0002-safety.md <<'MD'
# 0002. Safety

## 1. Stopping

Good: 0001, section 2. [0001](0001-storage.md), sections 1 and 2.
Good: section 2 of 0001. See sections 1 to 2 of [0001](0001-storage.md).
Good: section 2 of 0001, section 5 covers that. 0001, sections 9, 5, and 6 of the rules.
Good: 0001, section 2, 9 trains. 0001, sections 1 and 2, 9 trains.
Good: [their guide](https://example.com/guide.md), section 9. Train 0714, section 9.
Good: the car with label 0042, section 9. The heading ../guide.md ("Guide").
Good: [the guide](../guide.md) section 3. Standard 0001, section 9.1.
Broken: 0001, section 3. [0001](0001-storage.md), sections 1, 2, and 4.
Broken: section 5 of 0001. See sections 1 to 3 of [0001](0001-storage.md).
Broken: record 0009, section 1. [The guide](../guide.md) section 4.
Broken: section 6 of record 0001. See section 7 of the [guide](../guide.md).
Broken: 0001, section 7 and 8. Section 1 of record 0008.
Broken: 0002, section 2. The title above starts with the number of the record.
Broken: [0001](0001-storage.md) (section 9). 0001 (section 9).
Broken: [Saving](0001-storage.md#2-saving), section 9. 0001, sections 2 through 3.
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
// See record 0001,
// section 2.
// And sections 2
// and 8 of `docs/architecture/0001-storage.md`.
// A new paragraph starts after record 0001
//
// Section 9 of the rules, then section 7
//
// of 0001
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
sections="docs/architecture/0002-safety.md:12: docs/architecture/0001-storage.md has no section 3
docs/architecture/0002-safety.md:12: docs/architecture/0001-storage.md has no section 4
docs/architecture/0002-safety.md:13: docs/architecture/0001-storage.md has no section 5
docs/architecture/0002-safety.md:13: docs/architecture/0001-storage.md has no section 3
docs/architecture/0002-safety.md:14: there is no decision record 0009
docs/architecture/0002-safety.md:14: docs/guide.md has no section 4
docs/architecture/0002-safety.md:15: docs/architecture/0001-storage.md has no section 6
docs/architecture/0002-safety.md:15: docs/guide.md has no section 7
docs/architecture/0002-safety.md:16: docs/architecture/0001-storage.md has no section 7
docs/architecture/0002-safety.md:16: there is no decision record 0008
docs/architecture/0002-safety.md:17: docs/architecture/0002-safety.md has no section 2
docs/architecture/0002-safety.md:18: docs/architecture/0001-storage.md has no section 9
docs/architecture/0002-safety.md:18: docs/architecture/0001-storage.md has no section 9
docs/architecture/0002-safety.md:19: docs/architecture/0001-storage.md has no section 9
docs/architecture/0002-safety.md:19: docs/architecture/0001-storage.md has no section 3"
expected="AGENTS.md: \`notes/draft.txt\` $untracked
AGENTS.md: \`scripts/missing.sh\` $untracked
docs/process/checks.md: \`scripts/nowhere.sh\` $untracked
.github/workflows/ci.yml: \`scripts/*.py\` matches no file git tracks
.github/workflows/ci.yml: \`scripts/gone.sh\` $untracked
CODE_QUALITY.md:4: CONTRIBUTING.md has no heading \"Nope\"
CODE_QUALITY.md:6: CONTRIBUTING.md has no heading \"Gone\"
CODE_QUALITY.md:8: CONTRIBUTING.md has no heading \"Absent\"
$sections
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\"
src/lib.rs:6: docs/architecture/0001-storage.md has no section 8"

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
$sections
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\"
src/lib.rs:6: docs/architecture/0001-storage.md has no section 8"
git checkout -q AGENTS.md CONTRIBUTING.md

# A guide that git does not track is reported, and the script does not crash.
git rm -q --cached CODE_QUALITY.md
expect "a guide git does not track" "AGENTS.md: \`notes/draft.txt\` $untracked
AGENTS.md: \`scripts/missing.sh\` $untracked
CODE_QUALITY.md: this guide is missing, or not tracked by git; \`git add\` it
docs/process/checks.md: \`scripts/nowhere.sh\` $untracked
.github/workflows/ci.yml: \`scripts/*.py\` matches no file git tracks
.github/workflows/ci.yml: \`scripts/gone.sh\` $untracked
$sections
docs/guide.md:5: docs/README.md has no heading \"Project\"
scripts/tool.sh:4: \`GHOST.md\` is not a Markdown file git tracks
src/lib.rs:3: CONTRIBUTING.md has no heading \"Lost\"
src/lib.rs:6: docs/architecture/0001-storage.md has no section 8"

[ "$failures" -eq 0 ] || exit 1
echo "test-check-doc-paths: ok"
