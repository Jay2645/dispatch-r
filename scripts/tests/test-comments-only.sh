#!/bin/sh
# Tests that the comments-only hook in .pre-commit-config.yaml prints the
# comments of each type of file. The test makes a throwaway repository and
# stages one file of each type there. Each file holds one comment or one
# message. Most files also hold a line of code, and the hook must not print the
# code. The test also stages a page with words on it, a document, and a data
# file. The hook must not print their text.
#
# Before you run the test, install pre-commit and run
# `pre-commit run vale-sync`. That command downloads the grammars that Vale
# (https://vale.sh/) uses to read code. Run the test from the repository root:
#
#     sh scripts/tests/test-comments-only.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

cd "$repo" || exit 2
git init -q .
cp "$root/.pre-commit-config.yaml" .
cp -R "$root/.vale" .
git add .pre-commit-config.yaml

# `stage FILE START TEXT [END] [CODE]` writes START, TEXT, and END on one line of
# FILE, writes CODE on the next line, and stages the file. For a comment, START
# and END are the characters that open and close the comment, such as `<!--`
# and `-->`.
stage() {
    printf '%s%s%s\n%s\n' "$2" "$3" "${4:-}" "${5:-}" >"$1"
    git add "$1"
}

# `comment` calls `stage` and then adds TEXT to the list of sentences that the
# hook must print.
comment() {
    stage "$@"
    echo "$3" >>expected
}

comment a.rs '// ' 'The comment in a Rust file.' '' 'let marker_code = 1;'
comment a.py '# ' 'The comment in a Python file.' '' 'marker_code = 1'
comment a.sh '# ' 'The comment in a shell script.' '' 'marker_code=1'
comment a.js '// ' 'The comment in a JavaScript file.' '' 'let marker_code = 1;'
comment a.mjs '// ' 'The comment in a JavaScript module.' '' 'let marker_code = 1;'
comment a.css '/* ' 'The comment in a style sheet.' ' */' '.marker_code { color: black; }'
comment a.html '<!-- ' 'The comment in a page.' ' -->' '<p>marker_code</p>'
comment a.ftl '# ' 'The comment in a translation file.'
comment b.ftl 'name = ' 'The words on a screen.'
comment a.toml '# ' 'The comment in a TOML file.' '' 'marker_code = 1'
comment a.yml '# ' 'The comment in a YAML file.' '' 'marker_code: 1'
comment a.yaml '# ' 'The comment in a file that ends in yaml.' '' 'marker_code: 1'
comment a.ini '# ' 'The comment in an INI file.' '' 'marker_code = 1'
comment a.txt '# ' 'The comment in a list is read.' '' 'marker_code'
comment .gitignore '# ' 'The comment in a list of ignored files.' '' 'marker_code'
comment .gitattributes '# ' 'The comment in the settings of git.' '' 'marker_code text'
comment .gitmodules '# ' 'The comment in a list of submodules.' '' '[submodule "marker_code"]'
comment .editorconfig '# ' 'The comment in the settings of editors.' '' 'marker_code = 1'
comment .ignore '# ' 'The comment in a list of skipped folders.' '' 'marker_code'
comment Dockerfile '# ' 'The comment in the recipe of a container.' '' 'RUN echo marker_code'
comment .dockerignore '# ' 'The comment in the skip list of a container.' '' 'marker_code'
comment a.unlisted '# ' 'The comment in a file of a new type.'
stage b.html '<p>' 'This page is read.' '</p>'
stage a.md '' 'The sentence in a document.'
stage a.json '"' 'The text in a data file.' '"'

said=$(pre-commit run comments-only --hook-stage manual 2>&1) || fail "the hook failed: $said"
while read -r text; do
    case $said in *"$text"*) ;; *) fail "not printed: $text" ;; esac
done <expected
case $said in
*marker_code*) fail "the hook printed code: $said" ;;
esac
case $said in
*'in a document'* | *'in a data file'* | *'This page is read'*)
    fail "the hook printed text that it must leave out: $said"
    ;;
esac
# A style package would report the passive voice in the list and in the page.
case $said in
*PlainLanguage.* | *GlobalEnglish.*)
    fail "a style package reported on the text that the hook printed: $said"
    ;;
esac

[ "$failures" -eq 0 ] || exit 1
echo "test-comments-only: ok"
