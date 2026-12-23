#!/bin/sh
# Checks the comments in Rust (https://www.rust-lang.org/), Python
# (https://www.python.org/), and JavaScript source against the parts of the
# comment policy that a program can judge. The policy is in CODE_QUALITY.md,
# under "Comments". The script refuses:
#
#   - banners and dividers;
#   - a running commentary of steps ("Step 1:", "Now we ...");
#   - a comment about how the code changed (`previously this`, `we now`,
#     `after review`);
#   - "id" as a word in a comment, where prose uses ID and the name in the code
#     goes in backticks;
#   - a one-line doc comment that only repeats the name of the item below
#     it ("/// The name." over `pub name: String`);
#   - code that has been commented out;
#   - a to-do with nothing after it, even one with a name in brackets;
#   - an ordinary comment with more lines than MAX_LINES;
#   - a doc comment with more lines of text than MAX_DOC_LINES. The count skips
#     blank lines, example code, "TODO:" paragraphs, and the "# Errors",
#     "# Panics", and "# Safety" sections;
#   - an emoji or decorative symbol (box drawing, arrows, sparkles) in a
#     comment in a Rust, Python, or JavaScript file.
#
# The checks read line comments in Rust files. A few checks apply to one type of
# comment. For example, the length limit for doc comments applies only to "///"
# comments. The emoji check also reads "//" comments in JavaScript and "#"
# comments in Python. The emoji check ignores symbols in a one-line string. If a
# string runs over several lines, the check can report a symbol in the string by
# mistake.
#
# No script can tell whether a comment is useful and still true. The review
# before each commit judges that. The compiler's `missing_docs` warning catches
# missing doc comments.
#
# Clippy (https://github.com/rust-lang/rust-clippy), ruff
# (https://docs.astral.sh/ruff/), and ESLint (https://eslint.org/) do a similar
# job for code. None of them has a rule for banners, running commentary, or
# change stories. ruff's ERA001 and clippy find some commented-out code, but not
# in the forms below. The "only repeats the name" check needs the code line
# below the comment, which a prose linter such as Vale (https://vale.sh/) never
# reads. Clippy's too_long_first_doc_paragraph measures only a doc comment's
# first paragraph, so it would pass a short first sentence followed by a long
# second paragraph.
#
# A hit is nearly always a real problem. If it is a false alarm, reword the
# comment. The emoji check needs GNU grep with -P. Run this script from the
# repository root. The script checks every tracked file. To check only some
# files, name them after the command:
#
#     sh scripts/check-comments.sh [file ...]
#
# Lists every found problem. If anything is wrong, the script exits with status
# 1.

# No unset variables, and no file-name expansion: patterns and file names are
# used exactly as written.
set -u
set -f

# The longest an ordinary (non-doc) comment may run. A longer explanation
# belongs in the crate's README or a decision record.
MAX_LINES=12
# The most lines of text that a doc comment may have. CODE_QUALITY.md asks for
# one sentence describing what the item does.
MAX_DOC_LINES=3

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "check-comments: run this inside the git repository" >&2
    exit 2
fi

if ! echo x | LC_ALL=C.UTF-8 grep -qP '\x{2190}|x' 2>/dev/null; then
    echo "check-comments: the emoji check needs grep -P (GNU grep built with PCRE); install it and run this again" >&2
    exit 2
fi

if [ $# -eq 0 ]; then
    all_files=$(git -c core.quotePath=off ls-files '*.rs' '*.py' '*.js' '*.mjs')
else
    all_files=$(printf '%s\n' "$@" | grep -E '\.(rs|py|js|mjs)$')
fi
files=$(printf '%s\n' "$all_files" | grep -E '\.rs$')

# The decorative characters are emoji, pictographs, dingbats, sparkles,
# arrows, and box drawing. Plain ASCII punctuation is fine.
symbol='[\x{2190}-\x{21FF}\x{2500}-\x{257F}\x{2600}-\x{27BF}\x{2B00}-\x{2BFF}\x{1F000}-\x{1FAFF}]'
# Whole string literals, so a comment marker inside one is passed over.
double='"(?:[^"\\]|\\.)*"'
single="'(?:[^'\\\\]|\\\\.)*'"
rust_char="'(?:[^'\\\\]|\\\\.)'"
# shellcheck disable=SC2016 # the backticks are JavaScript's, not the shell's
template='`(?:[^`\\]|\\.)*`'
# From the start of the line, code and whole strings, then the comment marker
# and a symbol after it. In Rust, a "'" with no partner starts a lifetime.
python_comment="^(?:[^\"'#]|$double|$single)*+#.*$symbol"
rust_comment="^(?:[^\"'/]|/(?!/)|$double|$rust_char|')*+//.*$symbol"
js_comment="^(?:[^\"'\`/]|/(?!/)|$double|$single|$template)*+//.*$symbol"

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

    scan "history of the code; move this comment to the commit message" \
        '^[[:space:]]*//.*(^|[^A-Za-z])([Pp]reviously (this|it|we|the code|the function)|(was|were) (previously|formerly)|[Ww]as (refactored|rewritten)|[Rr]efactor(ed|ing)|[Ww]e now|[Oo]ld (implementation|code)|[Nn]ew implementation|[Rr]eviewers?|(in|In|during|During|per|Per|after|After|from|From) (the |a |code )?review)([^A-Za-z]|$)'

    scan "commented-out code; delete it" \
        '^[[:space:]]*//[[:space:]]*(let[[:space:]]+(mut[[:space:]]+)?[A-Za-z_(][^=]*=.*;|fn[[:space:]]+[a-z_][A-Za-z0-9_]*[(<].*|pub(\([a-z]+\))?[[:space:]]+(fn|struct|enum|mod|use|const|static|trait|type)[[:space:]].*[;{]|use[[:space:]]+[a-z_][A-Za-z0-9_]*(::.*)?;|impl([[:space:]]|<).*\{|(struct|enum)[[:space:]]+[A-Z][A-Za-z0-9_]*.*[;{]|return([[:space:]]+[^[:space:]]+)?;|(if|for|while|match)[[:space:]].*[)a-z_0-9][[:space:]]\{|\}?[[:space:]]*else[[:space:]]*\{|[A-Za-z_][A-Za-z0-9_:.]*!?\(.*\)\??;|[A-Za-z_][A-Za-z0-9_.]*[[:space:]]*[-+*/]?=[[:space:]][^=].*;|\})[[:space:]]*$'

    scan "a to-do with no reason; write what is missing and why it matters" \
        '//.*(TODO|FIXME|XXX|HACK)(\([^)]*\))?[[:space:]]*:?[[:space:]]*$'

    for file in $all_files; do
        [ -f "$file" ] || continue
        case $file in
        *.py) comment=$python_comment ;;
        *.rs) comment=$rust_comment ;;
        *) comment=$js_comment ;;
        esac
        LC_ALL=C.UTF-8 grep -nP -- "$comment" "$file" \
            | sed "s|^|$file:|; s|\$|   <- emoji or decorative symbol in a comment; use plain words|"
    done

    # "id" as a word in a comment's prose. Text in backticks and example code
    # between ``` fences in doc comments are code, and are passed over.
    for file in $files; do
        [ -f "$file" ] || continue
        reason="write ID in prose; put backticks around a name from the code"
        awk -v file="$file" -v reason="$reason" '
            /^[[:space:]]*\/\/[\/!][[:space:]]*```/ { fenced = !fenced; next }
            !/^[[:space:]]*\/\// { fenced = 0; next }
            fenced { next }
            {
                prose = $0
                sub(/^[[:space:]]*\/\/[\/!]?/, "", prose)
                gsub(/`[^`]*`/, "", prose)
                if (prose ~ /(^|[^A-Za-z0-9_])(id|ids|Id|Ids)([^A-Za-z0-9_]|$)/)
                    printf "%s:%d:%s   <- %s\n", file, NR, $0, reason
            }
        ' "$file"
    done

    # A one-line doc comment whose words, apart from little words, are only
    # the words of the name below it ("/// The name." over `pub name`).
    for file in $files; do
        [ -f "$file" ] || continue
        reason="only repeats the name below it; describe what the item does"
        awk -v file="$file" -v reason="$reason" '
            function words_of(text, list,    n, i, out) {
                n = split(tolower(text), list, /[^a-z0-9]+/)
                out = ""
                for (i = 1; i <= n; i++) {
                    if (list[i] !~ /^(|the|a|an|its|this|of|is|it|to)$/) out = out " " list[i]
                }
                return out
            }
            /^[[:space:]]*\/\/\/[^\/]/ { doc_lines++; doc = $0; doc_line = NR; next }
            /^[[:space:]]*#\[/ { next }
            {
                if (doc_lines == 1 && match($0, /[A-Za-z_][A-Za-z0-9_]*[[:space:]]*[:(<={,;]/)) {
                    line = $0
                    sub(/^[[:space:]]*/, "", line)
                    while (sub(/^(pub(\([a-z]+\))?|const|static|async|unsafe|fn|struct|enum|type|mod|trait)[[:space:]]+/, "", line)) { }
                    split(line, parts, /[^A-Za-z0-9_]/)
                    name = parts[1]
                    gsub(/[A-Z]/, "_&", name)
                    said = words_of(substr(doc, index(doc, "///") + 3))
                    named = " " words_of(name) " "
                    n = split(said, list, " ")
                    restated = n > 0
                    for (i = 1; i <= n; i++) if (index(named, " " list[i] " ") == 0) restated = 0
                    if (restated) printf "%s:%d:%s   <- %s\n", file, doc_line, doc, reason
                }
                doc_lines = 0
            }
        ' "$file"
    done

    # This loop counts the lines of text in each `///` doc comment. The loop
    # skips blank lines, example code, and the Errors, Panics, and Safety
    # sections. Text under any other heading is counted. Otherwise, a heading
    # such as "# Notes" could hide a long explanation. The loop also skips a
    # paragraph that starts with "TODO:". A note about unfinished work needs
    # room to say what is missing and why it matters.
    for file in $files; do
        [ -f "$file" ] || continue
        reason="longer than $MAX_DOC_LINES lines; describe what the item does in one sentence"
        awk -v max="$MAX_DOC_LINES" -v file="$file" -v reason="$reason" '
            function report() {
                if (text > max) {
                    printf "%s:%d: a doc comment of %d lines   <- %s\n", file, start, text, reason
                }
                text = 0; skipped = 0; todo = 0; fenced = 0; open = 0
            }
            /^[[:space:]]*\/\/\/([^\/]|$)/ {
                if (!open) { open = 1; start = NR }
                line = $0
                sub(/^[[:space:]]*\/\/\/[[:space:]]?/, "", line)
                if (line ~ /^(```|~~~)/) { fenced = !fenced; todo = 0; next }
                if (fenced) next
                if (line ~ /^# (Errors|Panics|Safety)[[:space:]]*$/) { skipped = 1; next }
                if (line ~ /^# Examples?[[:space:]]*$/) { skipped = 0; todo = 0; next }
                if (line ~ /^#/) { skipped = 0; todo = 0 }
                if (skipped) next
                if (line !~ /[^[:space:]]/) { todo = 0; next }
                if (line ~ /^TODO:/) todo = 1
                if (!todo) text++
                next
            }
            { if (open) report() }
            END { if (open) report() }
        ' "$file"
    done

    for file in $files; do
        [ -f "$file" ] || continue
        reason="longer than $MAX_LINES lines; move it to a README or a decision record"
        awk -v max="$MAX_LINES" -v file="$file" -v reason="$reason" '
            function report() {
                if (run > max) {
                    printf "%s:%d: an ordinary comment of %d lines   <- %s\n", file, start, run, reason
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
    echo "check-comments: the comments above break the comment policy in CODE_QUALITY.md." >&2
    exit 1
fi
exit 0
