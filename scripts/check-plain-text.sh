#!/bin/sh
# Checks that committed text makes sense to someone who has only this
# repository. It looks for the common ways a private reference slips in:
#
#   - a numbered or lettered phase ("phase 2", "Phase 1d", "Phase R"), or a
#     numbered work package;
#   - a mention of a private plan or of working folders that are never
#     committed;
#   - a TODO that names a stage of some plan instead of saying what the goal
#     is;
#   - a link to a chat with an LLM.
#
# Say what the goal is in plain words instead. See CONTRIBUTING.md, "Write for
# someone who has only this repository".
#
# The check will not catch everything, and the review before each commit does
# the rest. Run it from the repository root:
#
#     sh scripts/check-plain-text.sh
#     sh scripts/check-plain-text.sh --message .git/COMMIT_EDITMSG
#
# With --message, it reads only that commit message. It prints every offending
# line and exits with status 1 if there is one.

set -u

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "check-plain-text: run this inside the git repository" >&2
    exit 2
fi

# Files to leave alone: this script and its test (they have to spell the
# patterns out), the ignore list (it has to name the working folders), and the
# lock file.
skip='^(scripts/check-plain-text\.sh|scripts/tests/test-check-plain-text\.sh|\.gitignore|Cargo\.lock)$'

# One extended regular expression per line.
patterns='[Pp]hases?[ -]?[0-9]+[a-z]?([^0-9a-z]|$)
[Ww]ork[ -]package[ -]?[0-9]
(^|[^A-Za-z0-9])WP-?[0-9]
[Pp]hase [A-Z]([^A-Za-z]|$)
[Mm]aster[ -][Pp]lan
docs/(plans|handoffs)/
(^|[^A-Za-z0-9_])\.agent/
(TODO|FIXME|XXX)[^A-Za-z].*([Pp]hase|[Mm]ilestone|[Ss]print|[Ww]ork[ -]package|[Ss]tep [0-9])
(claude\.ai/(chat|code|project|share)|(chatgpt|chat\.openai)\.com/(c|codex|share)|gemini\.google\.com/(app|share))/'

# Prints each line of a commit message that has a private reference. Lines that
# start with `#` count, since git keeps them with `-m`. The diff that
# `git commit -v` adds below the scissors line is not part of the message.
search_message() {
    sed '/ ------------------------ >8 ------------------------$/,$d' "$1" |
        grep -E -- "$patterns" | sed 's/^/commit message: /'
}

# Prints each line of the repository's text files that has a private reference.
search_files() {
    git -c core.quotePath=off ls-files --cached --others --exclude-standard |
        sort -u | grep -Ev "$skip" |
        while IFS= read -r file; do
            [ -f "$file" ] || continue
            # -I passes over anything that is not text.
            grep -InE -- "$patterns" "$file" | sed "s|^|$file:|"
        done
}

if [ "${1:-}" = --message ]; then
    if ! [ -r "${2:-}" ]; then
        echo "check-plain-text: cannot read the commit message ${2:-}" >&2
        exit 2
    fi

    found=$(search_message "$2")
else
    found=$(search_files)
fi

if [ -n "$found" ]; then
    printf '%s\n' "$found"
    echo >&2
    echo "check-plain-text: the lines above point at something outside this repository." >&2
    echo "Say in plain words what the goal is instead. See CONTRIBUTING.md." >&2
    exit 1
fi
exit 0
