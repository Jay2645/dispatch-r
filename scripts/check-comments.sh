#!/bin/sh
# Checks the comments in Rust source against the parts of the comment policy
# that a program can judge. The policy is in CONTRIBUTING.md, under
# "Comments". This looks for:
#
#   - banners and dividers;
#   - a running commentary of steps ("Step 1:", "Now we ...");
#   - a comment that tells the story of a change ("previously this", "we
#     now");
#   - code that has been commented out;
#   - a to-do with nothing after it, whether or not it carries a name in
#     brackets;
#   - an ordinary comment that runs on for more than MAX_LINES lines.
#
# Only line comments are looked at, which is what Rust code uses. The check
# cannot tell whether a comment says anything useful, or whether it is still
# true. The review before each commit judges that. Missing doc comments
# are caught separately, by the compiler's `missing_docs` warning.
#
# The patterns are deliberately narrow, so a hit is nearly always real. If one
# is not, reword the comment. Run it from the repository root:
#
#     sh scripts/check-comments.sh
#
# It prints every offending line with the reason, and exits with status 1 if
# there is one.

# No unset variables, and no file-name expansion: patterns and file names are
# used exactly as written.
set -u
set -f

# The longest an ordinary (non-doc) comment may run. A longer explanation
# belongs in the crate's README or a decision record.
MAX_LINES=12

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "check-comments: run this inside the git repository" >&2
    exit 2
fi

files=$( { git -c core.quotePath=off ls-files '*.rs'; git -c core.quotePath=off ls-files --others --exclude-standard '*.rs'; } | sort -u)

# Reports every line of every file that matches the pattern, under a label.
scan() {
    label=$1
    pattern=$2
    for file in $files; do
        [ -f "$file" ] || continue
        grep -nE -- "$pattern" "$file" 2>/dev/null | sed "s|^|$file:|; s|\$|   <- $label|"
    done
}

old_ifs=$IFS
IFS='
'
found=$(
    scan "banner or divider" \
        '^[[:space:]]*//[/!]?[[:space:]]*[-=*#~_+]{4,}'

    scan "running commentary" \
        '^[[:space:]]*//[/!]?[[:space:]]*([Ss]tep [0-9]+[:.)]|(First|Now|Next|Then|Finally),? (we|let.?s) )'

    scan "tells the story of a change; that belongs in the commit message" \
        '^[[:space:]]*//.*(^|[^A-Za-z])([Pp]reviously (this|it|we|the code|the function)|(was|were) (previously|formerly)|[Ww]as (refactored|rewritten)|[Rr]efactor(ed|ing)|[Ww]e now|[Oo]ld (implementation|code)|[Nn]ew implementation)([^A-Za-z]|$)'

    scan "commented-out code; delete it" \
        '^[[:space:]]*//[[:space:]]*(let[[:space:]]+(mut[[:space:]]+)?[A-Za-z_(][^=]*=.*;|fn[[:space:]]+[a-z_][A-Za-z0-9_]*[(<].*|pub(\([a-z]+\))?[[:space:]]+(fn|struct|enum|mod|use|const|static|trait|type)[[:space:]].*[;{]|use[[:space:]]+[a-z_][A-Za-z0-9_]*(::.*)?;|impl([[:space:]]|<).*\{|(struct|enum)[[:space:]]+[A-Z][A-Za-z0-9_]*.*[;{]|return([[:space:]]+[^[:space:]]+)?;|(if|for|while|match)[[:space:]].*[)a-z_0-9][[:space:]]\{|\}?[[:space:]]*else[[:space:]]*\{|[A-Za-z_][A-Za-z0-9_:.]*!?\(.*\)\??;|[A-Za-z_][A-Za-z0-9_.]*[[:space:]]*[-+*/]?=[[:space:]][^=].*;|\})[[:space:]]*$'

    scan "a to-do must say what is missing and why it matters" \
        '//.*(TODO|FIXME|XXX|HACK)(\([^)]*\))?[[:space:]]*:?[[:space:]]*$'

    for file in $files; do
        [ -f "$file" ] || continue
        awk -v max="$MAX_LINES" -v file="$file" '
            function report() {
                if (run > max) {
                    printf "%s:%d: an ordinary comment of %d lines   <- longer than %d lines; move it to a README or a decision record\n", file, start, run, max
                }
            }
            /^[[:space:]]*\/\/([^\/!]|$)/ { if (run == 0) start = NR; run++; next }
            { report(); run = 0 }
            END { report() }
        ' "$file"
    done
)
IFS=$old_ifs

if [ -n "$found" ]; then
    printf '%s\n' "$found" | sort -u
    echo >&2
    echo "check-comments: the comments above break the comment policy in CONTRIBUTING.md." >&2
    exit 1
fi
exit 0
