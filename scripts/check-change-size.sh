#!/bin/sh
# Fails when a change is too big for a person to review in one sitting. The
# limit is 400 lines. Added lines, removed lines, and lines in tests all
# count. Lock files (Cargo.lock, package-lock.json) are not counted, because
# nobody reads them line by line.
#
# With no argument, the script measures what is staged. If you name a commit,
# the script measures everything since that commit. Name `origin/main` to get
# the size that a pull request would have. Sometimes one staged change sits on
# top of another, and neither is committed yet. To measure only the upper
# change, pass --cached and the tree of the lower change. Here is a command
# for each case:
#
#     sh scripts/check-change-size.sh
#     sh scripts/check-change-size.sh origin/main
#     GIT_INDEX_FILE=.git/upper-index sh scripts/check-change-size.sh --cached <tree of the change below>
#
# You can also pass a commit after --cached. The script then counts every
# line that differs between that commit and the staged files.
#
# GitHub (https://github.com/) has actions such as pr-size-labeler, but they
# measure a pull request after it is open. This script runs before the commit,
# while a big change is still easy to split. The script takes the line counts
# from git and compares the total with the limit.

set -u

limit=400
if [ $# -eq 0 ]; then
    numstat=$(git diff --cached --numstat) || exit 2
elif [ "$1" = --cached ] && [ $# -eq 2 ]; then
    numstat=$(git diff --cached --numstat "$2") || exit 2
else
    numstat=$(git diff --numstat "$1...HEAD") || exit 2
fi

# Binary files show "-" for both counts, which awk adds as 0.
changed=$(printf '%s\n' "$numstat" | awk -F '\t' '
    $3 ~ /(^|\/)(Cargo\.lock|package-lock\.json)$/ { next }
    { total += $1 + $2 }
    END { print total + 0 }')

if [ "$changed" -gt "$limit" ]; then
    echo "check-change-size: $changed changed lines, over the limit of $limit." >&2
    echo "check-change-size: split it into changes that each stand on their own (CONTRIBUTING.md, \"Steps for every change\")." >&2
    exit 1
fi
