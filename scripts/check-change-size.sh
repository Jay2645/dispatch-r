#!/bin/sh
# Fails when a change is too big for a person to review in one sitting: more
# than 400 changed lines (added plus removed), tests included. Lock files
# (Cargo.lock, package-lock.json) are not counted, since nobody reads them
# line by line. With no argument it measures what is staged; with a commit, it
# measures everything since that commit, as a pull request does; with
# --cached and a commit or tree, it measures what is staged against that base,
# for a change staged on top of another that is not committed yet:
#
#     sh scripts/check-change-size.sh
#     sh scripts/check-change-size.sh origin/main
#     GIT_INDEX_FILE=.git/upper-index sh scripts/check-change-size.sh --cached <tree of the change below>
#
# Similar tools: the size actions on GitHub's marketplace (such as
# pr-size-labeler) judge a pull request once it is open; none runs before a
# commit, where a too-big change is cheapest to split. git already counts the
# lines; this adds the limit.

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
