#!/bin/sh
# Tests check-ignored-files.sh on a throwaway repository with this project's
# .gitignore. Private notes, working files, and backup copies must be refused
# even when `git add -f` staged them, and a source folder that happens to be
# named backups must pass. Run it from the repository root:
#
#     sh scripts/tests/test-check-ignored-files.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

cd "$repo" || exit 2
git init -q .
cp "$root/.gitignore" .gitignore

refused='AGENTS.local.md
docs/process/words.local.md
.claude/settings.local.json
notes.bak
src/lib.rs.bk
scripts/gate.py.bak-guard
merge.orig
draft.md~
backups/copy.txt'
source_file=crates/x/src/backups/mod.rs

for file in $refused $source_file; do
    mkdir -p "$(dirname "$file")"
    echo text >"$file"
done

git add .gitignore "$source_file"
if ! said=$(sh "$root/scripts/check-ignored-files.sh" 2>&1); then
    echo "FAIL: refuses a repository with only $source_file: $said"
    failures=$((failures + 1))
fi

for file in $refused; do
    git add -f "$file"
    said=$(sh "$root/scripts/check-ignored-files.sh" 2>&1) && {
        echo "FAIL: exits 0 with $file staged"
        failures=$((failures + 1))
    }
    case $said in *"$file"*) ;; *)
        echo "FAIL: does not name $file"
        failures=$((failures + 1))
        ;;
    esac
    git rm -q --cached "$file"
done

[ "$failures" -eq 0 ] || exit 1
echo "test-check-ignored-files: ok"
