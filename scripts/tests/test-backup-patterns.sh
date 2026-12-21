#!/bin/sh
# Tests the backup-file patterns on a throwaway repository: .gitignore must
# ignore, and the no-backup-files hook in .pre-commit-config.yaml must refuse,
# backup copies (*.bak, *.bak-*, *.orig, *~, rustfmt's *.rs.bk, and
# the top-level backups/), and both must leave alone a source folder that happens
# to be named backups. It needs pre-commit (pip install pre-commit). Run it
# from the repository root:
#
#     sh scripts/tests/test-backup-patterns.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

if ! command -v pre-commit >/dev/null 2>&1; then
    echo "test-backup-patterns: pre-commit is not installed (pip install pre-commit)" >&2
    exit 2
fi

cd "$repo" || exit 2
git init -q .
cp "$root/.gitignore" .gitignore
# Only the hook under test, so nothing needs downloading.
{
    echo "repos:"
    echo "  - repo: local"
    echo "    hooks:"
    sed -n '/- id: no-backup-files/,/^$/p' "$root/.pre-commit-config.yaml"
} >.pre-commit-config.yaml

backups='notes.bak
src/lib.rs.bk
scripts/gate.py.bak-guard
merge.orig
draft.md~
backups/copy.txt'
source_file=crates/x/src/backups/mod.rs

for file in $backups $source_file; do
    mkdir -p "$(dirname "$file")"
    echo text >"$file"
done

for file in $backups; do
    git check-ignore -q "$file" || {
        echo "FAIL: .gitignore does not ignore $file"
        failures=$((failures + 1))
    }
done
if git check-ignore -q "$source_file"; then
    echo "FAIL: .gitignore ignores $source_file"
    failures=$((failures + 1))
fi

# shellcheck disable=SC2086 # one path per line, none with spaces
git add -f $backups $source_file .pre-commit-config.yaml
said=$(pre-commit run no-backup-files --all-files 2>&1)
for file in $backups; do
    case $said in *"$file"*) ;; *)
        echo "FAIL: the hook does not refuse $file"
        failures=$((failures + 1))
        ;;
    esac
done
case $said in *"$source_file"*)
    echo "FAIL: the hook refuses $source_file"
    failures=$((failures + 1))
    ;;
esac

[ "$failures" -eq 0 ] || exit 1
echo "test-backup-patterns: ok"
