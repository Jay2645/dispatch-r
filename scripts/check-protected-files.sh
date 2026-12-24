#!/bin/sh
# Checks whether a change touches a file that docs/process/protected-files.txt
# lists. Edited, deleted, and renamed files all count. With no argument, the
# script reads the staged change. If the change touches a protected file, the
# script prints the name of the file and exits with status 1:
#
#     sh scripts/check-protected-files.sh
#
# With a base commit, the script reads every change since that commit. Each
# protected file that changed gets a GitHub (https://github.com/) note. The
# script then exits with status 0:
#
#     sh scripts/check-protected-files.sh origin/main
#
# GitHub can ask for a review when someone changes a file listed in CODEOWNERS.
# This project uses a script because a script can stop a commit before it is
# made. A CODEOWNERS file has to name someone's GitHub account, and this project
# keeps personal details out of the repository.

set -u

list=docs/process/protected-files.txt
if [ $# -eq 0 ]; then
    changed=$(git -c core.quotePath=false diff --cached --name-only --no-renames) || exit 2
    protected=$(git show ":$list") || exit 2
    before=HEAD
else
    changed=$(git -c core.quotePath=false diff --name-only --no-renames "$1...HEAD") || exit 2
    protected=$(git show "HEAD:$list") || exit 2
    before=$(git merge-base "$1" HEAD) || exit 2
fi

# A change can take a file off the list and edit the same file. The script reads
# the old list too, so that it still finds the file. If the change creates the
# list, there is no old list to read.
if git cat-file -e "$before:$list" 2>/dev/null; then
    protected="$protected
$(git show "$before:$list")"
fi

found=$(printf '%s\n' "$changed" | grep -Fx -e "$protected")
[ -n "$found" ] || exit 0

if [ $# -gt 0 ]; then
    printf '%s\n' "$found" | while read -r file; do
        echo "::notice file=$file,title=Protected file::See \"Protected code\" in CONTRIBUTING.md for the rules about changing this file."
    done
    exit 0
fi

echo "These files are protected. Change a protected file only if your task names it."
printf '%s\n' "$found"
echo "If your task names every file above, commit with SKIP=check-protected-files."
exit 1
