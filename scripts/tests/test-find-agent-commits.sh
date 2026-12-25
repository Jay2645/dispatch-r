#!/bin/sh
# Tests scripts/find-agent-commits.sh in a throwaway repository. The last tests
# read our own workflows. Run the tests from the repository root:
#
#     sh scripts/tests/test-find-agent-commits.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
failures=0

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

commit() {
    printf '%b' "$1" |
        git -c user.name=t -c user.email=t@example.com commit -q --allow-empty --cleanup=verbatim -F -
}

# `expect STATUS OUTPUT RANGE CASE` runs the script on a range of commits.
expect() {
    said=$(sh "$root/scripts/find-agent-commits.sh" "$3" 2>/dev/null)
    status=$?
    [ "$status" -eq "$1" ] || fail "$4: the script exited with status $status instead of $1"
    [ "$said" = "$2" ] || fail "$4: the script printed '$said' instead of '$2'"
}

# `expect_line WORKFLOW TEXT` looks for the text in one of our workflows.
expect_line() {
    grep -qF -- "$2" "$root/.github/workflows/$1" || fail "$1 does not contain '$2'"
}

cd "$repo" || exit 2
git init -q .
commit 'Start\n\nAssisted-by: LLM\n'
commit 'Add the roster\n\nThe list was empty.\n'
expect 0 agent=false HEAD^..HEAD "a commit with no Assisted-by line"

commit 'Read the roster\n\nThe list was empty.\n\nAssisted-by: LLM\nCo-Authored-By: Sam <sam@example.com>\n'
expect 0 agent=true HEAD^..HEAD "a commit with an Assisted-by line"

commit 'Sort the roster\n\nThe list had no order.\n'
expect 0 agent=true HEAD~3..HEAD "one of three commits has an Assisted-by line"
expect 0 agent=false HEAD^..HEAD "a commit made after an agent commit"

commit 'Explain the line\n\nAssisted-by: LLM\nis what an agent writes.\n\nPeople can leave it out.\n'
expect 0 agent=false HEAD^..HEAD "an Assisted-by line in the middle of a commit message"

commit 'Print the roster\n\nA club wants it on paper.\n\nAssisted-by:\n'
expect 0 agent=false HEAD^..HEAD "an Assisted-by line with no value"

expect 0 agent=false HEAD..HEAD "a range with no commits"
expect 128 "" missing..HEAD "a range that git cannot read"

expect_line ci.yml 'sh scripts/find-agent-commits.sh HEAD^1..HEAD^2 '
expect_line description.yml 'sh scripts/find-agent-commits.sh HEAD^1..HEAD^2'
expect_line ci.yml 'id: commits'
expect_line description.yml 'id: commits'
# The workflow reads a description only if the description itself has an agent's
# mark. The commits do not show who wrote a description.
expect_line description.yml "by_agent=\$(sh scripts/find-agent-description.sh description.md)"
expect_line description.yml "BY_AN_AGENT: \${{ steps.commits.outputs.description }}"
expect_line description.yml "if [ \"\$BY_AN_AGENT\" = true ]; then"
# The event that started the workflow can hold an older description.
read_description="gh api \"repos/\$GITHUB_REPOSITORY/pulls/\$PULL_REQUEST\" --jq '.body // \"\"' > description.md"
expect_line description.yml "$read_description"
# If aislop scanned every file, it would report code that the pull request does
# not change.
expect_line ci.yml 'scan . --changes --base HEAD^1 '

# Every step below the step `commits` has to run only for an agent. A step with no
# such condition would run on a person's pull request.
for workflow in ci.yml description.yml; do
    unguarded=$(awk '
        function finish() {
            if (step != "" && !guarded) print step
            step = ""
        }
        /^  [a-z-]+:$/ { finish(); below = 0 }
        /^        id: commits$/ { below = 1; next }
        below && /^      - / { finish(); step = $0; guarded = 0 }
        /^        if: (always\(\) && )?steps\.commits\.outputs\.agent == .true.$/ { guarded = 1 }
        /^        if: \$\{\{ !cancelled\(\) && steps\.commits\.outputs\.agent == .true. \}\}$/ { guarded = 1 }
        END { finish() }
    ' "$root/.github/workflows/$workflow")
    [ -z "$unguarded" ] || fail "$workflow runs a step for everyone: $unguarded"
done

[ "$failures" -eq 0 ] || exit 1
echo "test-find-agent-commits: ok"
