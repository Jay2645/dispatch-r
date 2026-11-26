#!/bin/sh
# Checks that committed text makes sense to someone who has only this
# repository. It looks for the common ways a private reference slips in:
#
#   - a numbered or lettered phase ("phase 2", "Phase 1d", "Phase R"), or a
#     numbered work package;
#   - a mention of a private plan or of working folders that are never
#     committed;
#   - a TODO that names a stage of some plan instead of saying what the goal
#     is.
#
# Say what the goal is in plain words instead. See CONTRIBUTING.md, "Write for
# someone who has only this repository".
#
# The check is deliberately simple. It will not catch everything, and the
# review before each commit does the rest. Run it from the repository root:
#
#     sh scripts/check-plain-text.sh
#
# It prints every offending line and exits with status 1 if there is one.

# No unset variables, and no file-name expansion: patterns and file names are
# used exactly as written.
set -u
set -f

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "check-plain-text: run this inside the git repository" >&2
    exit 2
fi

# Files to leave alone: this script (it has to spell the patterns out), the
# ignore list (it has to name the working folders), and the lock file.
skip='^(scripts/check-plain-text\.sh|\.gitignore|Cargo\.lock)$'

# One extended regular expression per line.
patterns='[Pp]hases?[ -]?[0-9]+[a-z]?([^0-9a-z]|$)
[Ww]ork[ -]package[ -]?[0-9]
(^|[^A-Za-z0-9])WP-?[0-9]
[Pp]hase [A-Z]([^A-Za-z]|$)
[Mm]aster[ -][Pp]lan
docs/(plans|handoffs)/
(^|[^A-Za-z0-9_])\.agent/
(TODO|FIXME|XXX)[^A-Za-z].*([Pp]hase|[Mm]ilestone|[Ss]print|[Ww]ork[ -]package|[Ss]tep [0-9])'

files=$( { git -c core.quotePath=off ls-files; git -c core.quotePath=off ls-files --others --exclude-standard; } | sort -u | grep -Ev "$skip")

old_ifs=$IFS
IFS='
'
found=$(
    for file in $files; do
        [ -f "$file" ] || continue
        # Skip anything that is not text.
        grep -Iq . "$file" 2>/dev/null || continue
        for pattern in $patterns; do
            grep -nE -- "$pattern" "$file" 2>/dev/null | sed "s|^|$file:|"
        done
    done | sort -u
)
IFS=$old_ifs

if [ -n "$found" ]; then
    printf '%s\n' "$found"
    echo >&2
    echo "check-plain-text: the lines above point at something outside this repository." >&2
    echo "Say in plain words what the goal is instead. See CONTRIBUTING.md." >&2
    exit 1
fi
exit 0
