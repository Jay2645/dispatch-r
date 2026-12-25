#!/bin/sh
# Reports every staged or committed file that .gitignore lists. Git normally
# does not stage such a file, but `git add -f` stages it anyway. Run the script
# from the repository root:
#
#     sh scripts/check-ignored-files.sh
#
# Lists every found problem. If anything is wrong, the script exits with status
# 1.

set -u

# Only this repository's .gitignore files count. The files that a person has
# told git to ignore everywhere are left out.
files=$(git ls-files --cached --ignored --exclude-per-directory=.gitignore) || exit 2
[ -n "$files" ] || exit 0

echo "These files are listed in .gitignore and must not be committed."
echo "Run this command for each one: git rm --cached <file>"
printf '%s\n' "$files"
exit 1
