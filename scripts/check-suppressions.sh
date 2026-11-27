#!/bin/sh
# Checks that every "# noqa" in the project's Python, and every file-wide
# "# ruff: noqa", says why the warning is switched off. The reason is three or
# more words, either after the rule codes on the same line or in a comment on
# the line just above:
#
#     # The argument list is fixed, never taken from a user.
#     subprocess.run(["git", "status"])  # noqa: S603
#     value = table[key]  # noqa: PLR2004 - the size the protocol fixes
#
# Why our own: ruff's PGH004 wants rule codes on every "# noqa", and RUF100
# flags one that suppresses nothing, but neither asks for a reason, and no
# Python linter does. The other languages have their own: clippy's
# allow_attributes_without_reason wants `#[expect(..., reason = "...")]` in
# Rust (Cargo.toml), and ESLint's eslint-comments/require-description does the
# same for "eslint-disable" in JavaScript. Run it from the repository root,
# with no arguments for every tracked Python file, or with the files to read:
#
#     sh scripts/check-suppressions.sh [file.py ...]
#
# It prints every "# noqa" with no reason, and exits with status 1 if there is
# one.

set -u

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "check-suppressions: run this inside the git repository" >&2
    exit 2
fi

if [ $# -eq 0 ]; then
    # One tracked file per line; file names with spaces are not supported.
    # shellcheck disable=SC2046 # word splitting on the file list is the point
    set -- $(git -c core.quotePath=off ls-files '*.py')
fi

# Prints "file:line: text" for each "# noqa" in one file that has no reason.
# The awk program uses only POSIX features, so it runs the same under gawk and
# mawk (the default awk on Ubuntu, where the automatic checks run).
scan() {
    awk -v file="$1" '
        # The number of words in a piece of text: runs of characters that hold
        # at least one letter.
        function words(text,    count, i, parts) {
            count = 0
            for (i = split(text, parts, /[[:space:]]+/); i > 0; i--) {
                if (parts[i] ~ /[A-Za-z]/) count++
            }
            return count
        }
        # A comment line that gives a reason, and is not a suppression itself.
        function reason_line(line) {
            if (line !~ /^[[:space:]]*#/ || line ~ /noqa/) return 0
            sub(/^[[:space:]]*#+/, "", line)
            return words(line) >= 3
        }
        # "# noqa", or the file-wide "# ruff: noqa", optionally with rule codes
        # such as "E501, S603". The codes are part of the match, so a code is
        # never taken for a word of the reason.
        function bare_noqa(line) {
            if (!match(line, /#[[:space:]]*(ruff:[[:space:]]*)?noqa(:[[:space:]]*[A-Z]+[0-9]+([[:space:]]*,?[[:space:]]*[A-Z]+[0-9]+)*)?/)) return 0
            return words(substr(line, RSTART + RLENGTH)) < 3
        }

        bare_noqa($0) && !reason_line(previous) {
            printf "%s:%d: %s   <- say why this warning is switched off\n", file, FNR, $0
        }
        { previous = $0 }
    ' "$1"
}

found=$(
    for file in "$@"; do
        case $file in *.py) ;; *) continue ;; esac
        [ -f "$file" ] || continue
        scan "$file"
    done
)

if [ -z "$found" ]; then
    exit 0
fi
printf '%s\n' "$found"
echo >&2
echo "check-suppressions: give each \"# noqa\" a reason (CONTRIBUTING.md, under \"Getting set up\")." >&2
exit 1
