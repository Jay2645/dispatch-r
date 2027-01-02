#!/bin/sh
# Builds the code, runs the tests, and runs most of the project's other checks.
# docs/process/checks.md names the checks that the script leaves out. Run the
# script from the repository root:
#
#     sh scripts/run-checks.sh
#
# To check a commit message too, save the message in a file and give the script
# the name of the file:
#
#     sh scripts/run-checks.sh message.txt
#
# If you also give the script an option, put the option before the file.
#
# pre-commit (https://pre-commit.com) runs the checks that
# .pre-commit-config.yaml lists. The quick checks run first. They look at
# wording, comments, and paths, among other things. If a quick check fails, the
# other quick checks still run. The script then names every quick check that
# failed, and stops. The slow checks run after every quick check has passed. If
# a slow check fails, the other slow checks still run. Before the quick checks
# of your files start, scripts/check-tools.py looks for the tools that the
# checks need. If a tool is missing, scripts/run-checks.sh stops at once. In an
# LLM agent's clone, it also stops at once if a git hook is missing. Do not edit
# files during the run. If a file changes while a check runs, pre-commit reports
# that the check failed.
#
# This script starts pre-commit several times. A Makefile or just
# (https://just.systems/) could do that too. But then you would have to install
# one more tool.
#
# If you have staged all your changes and every check passes, the script saves
# an empty file in the folder review-records/passed-checks, inside the .git
# folder. If Claude Code (https://claude.com/product/claude-code) runs on your
# own computer, its hooks refuse any other command that writes there. The checks
# also read edits that are not staged, but git would leave those edits out of
# the commit. The name of the file is the hash that `git write-tree` prints for
# the staged files. If you stage an edit later, the hash changes, so run the
# script again.
#
# A later run can skip the slowest tests. They have the alias `program-tests` or
# `mutation-tests` in .pre-commit-config.yaml. The script skips them if only
# comments and documents changed since the last run in which every check passed.
# scripts/compare-without-comments.py finds out whether anything else changed.
# If that script cannot find out, all these tests run. If the slowest tests were
# skipped, the script saves its empty file in the folder
# review-records/passed-without-slow-tests. You can then ask for a review.
# Before you push such files, run the script with --full:
#
#     sh scripts/run-checks.sh --full
#
# If every check has already passed on the staged files, the script prints that
# and stops at once, even with --full. If you gave it a commit message, the
# script still checks the message. To run every check again, use this command:
#
#     sh scripts/run-checks.sh --full --dry-run
#
# Even with --full, this script can skip some tests of our scripts. It skips
# such a test if none of the files that the test reads changed since the last
# run in which every check passed. Each test names those files in its `files`
# setting in .pre-commit-config.yaml. A run that includes the slowest tests
# always includes these checks too:
#
# - a check that GitHub (https://github.com/) does not run
# - a check of our scripts that has no `files` setting
# - a test that failed and has not passed since then
#
# If a check failed on GitHub after you pushed, repair the problem, stage the
# repair, and give the script the ID of the failed check:
#
#     sh scripts/run-checks.sh --repair CHECK
#
# The ID is in .pre-commit-config.yaml. If several checks failed, put commas
# between their IDs. The script then runs the quick checks, the checks that
# failed, and the slow checks that the repair can affect. It also runs the
# checks that GitHub does not run. To find out what the repair changed, the
# script looks for the newest commit that you pushed and that passed every
# check. If there is no such commit, the script does a complete run as with
# --full, and adds the checks that failed. It also does so if your branch
# changes more than tools and pages for working on the project.
# scripts/find-shipping-files.py decides that. The script saves the result of a
# repair in the folder review-records/passed-after-repair.
#
# The hook `tests` runs the tests of our Rust (https://www.rust-lang.org/) code.
# The hook has no `files` setting. If your change cannot affect that code, the
# script skips this hook, even with --full and even if the hook failed before.
# The script then also skips every hook with the alias `rust-steps`, such as
# Clippy (https://github.com/rust-lang/rust-clippy). scripts/pick-checks.py
# finds out what your change can affect. GitHub uses the same script and skips
# the same checks. On your computer, these checks also run after a change to
# .pre-commit-config.yaml, which holds their commands, and after a change to
# other-layouts/, because the tests read the layouts that you have downloaded
# there.
#
# git-test (https://github.com/mhagger/git-test) also records which files
# passed. But it saves no result while you have changes that are not committed,
# and this project reviews a change before the commit.
#
# To ask whether the checks passed on some files, give the script the hash that
# `git write-tree` printed for the files:
#
#     sh scripts/run-checks.sh --has-passed HASH
#
# If the checks passed, the script prints nothing and exits with status 0. It
# does the same after a run with --repair, and after a run that skipped the
# slowest tests. If the checks have not passed, the script prints what to do and
# exits with status 1. Any other status means that the script could not find
# out. Before scripts/write-review-brief.py writes a brief, it asks this
# question.
#
# If an LLM agent pushes, pre-commit first runs this script with the option
# --check-push. If the slowest tests were skipped on the pushed files, the
# script refuses the push.
#
# If the first option is --dry-run, the script runs the checks and shows which
# file it would save:
#
#     sh scripts/run-checks.sh --dry-run
#
# The script measures the size of your change. It also looks for changed lines
# of Python (https://www.python.org/) and Rust that no test checks. For these
# jobs, the script looks at every line that your branch changed. If your branch
# builds on the branch of another pull request, give the script the name of that
# branch:
#
#     sh scripts/run-checks.sh --base BRANCH
#
# The script then looks only at the lines that you changed on top of BRANCH.
#
# If your computer has the version of Python that .github/workflows/ci.yml
# names, the checks run with that version. For those runs, the script makes a
# virtual environment (https://docs.python.org/3/library/venv.html) inside the
# .git folder. The first run installs the packages in tools/requirements-dev.txt
# there, so it needs the internet. If your computer does not have that version,
# the script prints a message, and the checks run with the Python that you have.
#
# uv (https://docs.astral.sh/uv/), tox (https://tox.wiki/), and nox
# (https://nox.thea.codes/) can also run a command with a chosen version of
# Python. uv can even download that version. But then you would have to install
# one more tool.

set -u

records=$(git rev-parse --path-format=absolute --git-common-dir)/review-records || exit
full_runs=$records/passed-checks
short_runs=$records/passed-without-slow-tests
repair_runs=$records/passed-after-repair
if [ "${1:-}" = --has-passed ]; then
    tree=${2:-}
    if [ -z "$tree" ]; then
        echo "Give the hash that \`git write-tree\` prints after --has-passed."
        exit 2
    fi

    if [ -f "$full_runs/$tree" ] || [ -f "$short_runs/$tree" ] || [ -f "$repair_runs/$tree" ]; then
        exit 0
    fi

    echo "The checks have not passed on the staged files (tree $tree)."
    echo "Stage all your changes, and run \`sh scripts/run-checks.sh\`. If a check fails, the script names it."
    echo "If you staged your changes in another index file, docs/process/review.md gives the commands."
    exit 1
fi

if [ "${1:-}" = --check-push ]; then
    # pre-commit puts the pushed commit in PRE_COMMIT_TO_REF. If you run the
    # command by hand, the script looks at your last commit.
    tree=$(git rev-parse --verify --quiet "${PRE_COMMIT_TO_REF:-HEAD}^{tree}") || exit
    if [ -f "$short_runs/$tree" ] && [ ! -f "$full_runs/$tree" ] && [ ! -f "$repair_runs/$tree" ]; then
        echo "The slowest tests have not run on the files that you want to push."
        echo "Run \`sh scripts/run-checks.sh --full\`. Then push again."
        exit 1
    fi

    exit 0
fi

# On an MVP branch, scripts/run-unless-mvp.sh skips some checks unless
# EVERY_CHECK is `yes`.
export EVERY_CHECK=yes
status=0
dry_run=no
full=no
failed_on_github=
# The hooks check-untested-lines, check-branch-size, and mutants read
# CHANGE_BASE. If CHANGE_BASE is not set, the hooks look at every line that your
# branch changed.
unset CHANGE_BASE
while :; do
    case ${1:-} in
        --dry-run) dry_run=yes ;;
        --full) full=yes ;;
        --repair)
            failed_on_github=${2:-}
            case $failed_on_github in
                "" | -*)
                    echo "Give the ID of the check that failed on GitHub after --repair."
                    exit 2
                    ;;
            esac

            full=yes
            shift
            ;;
        --base)
            branch=${2:-}
            if [ -n "$branch" ] && [ "$branch" = "$(git branch --show-current)" ]; then
                echo "You are on the branch \"$branch\". Give --base the branch that yours builds on."
                exit 2
            fi

            if ! CHANGE_BASE=$(git merge-base "refs/remotes/origin/$branch" HEAD 2>/dev/null); then
                echo "The script could not find where your branch left the branch \"$branch\" of origin."
                echo "Run \`git fetch origin BRANCH\`. Then run \`sh scripts/run-checks.sh --base BRANCH\`."
                exit 2
            fi

            # You can stage a change on the last commit of the other branch and
            # commit nothing yet. If the other branch has more commits than
            # that, the script would leave out the lines of your own commits.
            head=$(git rev-parse HEAD)
            if [ "$CHANGE_BASE" = "$head" ] && [ "$(git rev-parse "refs/remotes/origin/$branch")" != "$head" ]; then
                echo "The branch \"$branch\" has all your commits and more. Give --base the branch that yours builds on."
                echo "If \"$branch\" is that branch, move your change onto its newest commit first."
                exit 2
            fi

            export CHANGE_BASE
            shift
            ;;
        -*)
            echo "The script does not have the option \"$1\"."
            exit 2
            ;;
        *) break ;;
    esac
    shift
done

if [ $# -gt 1 ]; then
    echo "The script does not use \"$2\". Put the options first and the message file last."
    exit 2
fi

folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT

# Prints why the checks cannot use the version of Python that GitHub uses. The
# script prints the same message again after every check has passed.
keep_your_python() {
    python_message="$1 The checks run with your own Python instead."
    echo "$python_message"
}

# Puts the version of Python that GitHub uses first on the PATH. If your
# computer does not have that version, the function prints a message and leaves
# the PATH as it is. pre-commit is one of the installed packages, so the hooks
# with the setting `language: python` use the same version.
use_python_of_github() {
    version=$(sed -n 's/^  PYTHON_VERSION: "\([0-9.]*\)"$/\1/p' .github/workflows/ci.yml 2>/dev/null)
    if [ -z "$version" ]; then
        keep_your_python "The file .github/workflows/ci.yml does not name a version of Python."
        return
    fi

    if ! command -v "python$version" >/dev/null; then
        keep_your_python "GitHub runs the checks with Python $version. Your computer does not have Python $version."
        return
    fi

    packages=tools/requirements-dev.txt
    environment=$(git rev-parse --absolute-git-dir)/python-$version
    # After every package is installed, the script saves a copy of the list of
    # packages. If the copy is missing or differs from the list, the script
    # installs the packages again. It also does so if pip does not start,
    # because the installed programs stop working after someone moves the clone.
    if ! cmp -s "$packages" "$environment/requirements-dev.txt" || ! "$environment/bin/pip" --version >/dev/null 2>&1; then
        echo "The script installs the packages in $packages for Python $version."
        if ! "python$version" -m venv --clear "$environment" ||
            ! "$environment/bin/pip" install --quiet --disable-pip-version-check -r "$packages" ||
            ! cp "$packages" "$environment/requirements-dev.txt"; then
            keep_your_python "The script could not install the packages for Python $version."
            return
        fi
    fi

    PATH=$environment/bin:$PATH
    export PATH
}

# Runs pre-commit, shows its output, and saves a copy of the output.
run() {
    {
        pre-commit run --color never "$@" 2>&1
        echo $? >"$folder/status.txt"
    } | tee -a "$folder/output.txt" "$folder/tests.txt"
    [ "$(cat "$folder/status.txt")" -eq 0 ] || status=1
}

# Lists the new files and the edited files that are not staged.
unstaged_files() {
    git diff --name-only
    git ls-files --others --exclude-standard
}

# Prints the commit where your branch left the main branch. If you gave --base,
# prints the commit where your branch left that branch.
start_of_branch() {
    branch_start=${CHANGE_BASE:-$(git merge-base origin/main HEAD 2>/dev/null)}
    echo "$branch_start"
}

# Prints the newest commit of your branch that you pushed and that passed every
# check.
newest_passed_push() {
    pushed=refs/remotes/origin/$(git branch --show-current)
    git log --format='%H %T' "$(start_of_branch)..$pushed" 2>/dev/null | while read -r commit files; do
        if [ -f "$full_runs/$files" ]; then
            echo "$commit"
            break
        fi
    done
}

# Finds out whether --repair may skip checks. If it may, the function saves in
# `repaired` the commit that `newest_passed_push` prints. If not, the function
# prints the reason, and every check runs.
prepare_repair() {
    repaired=$(newest_passed_push)
    if [ -z "$repaired" ]; then
        reason="you have not pushed a commit on this branch that passed every check"
    elif ! shipping=$(python3 scripts/find-shipping-files.py "$(start_of_branch)" "$tree"); then
        reason="scripts/find-shipping-files.py failed"
    elif [ -n "$shipping" ]; then
        reason="your branch changes $(echo "$shipping" | head -n 1), and --repair is only for tools and pages for working on the project"
    elif [ -n "$(unstaged_files)" ]; then
        reason="some of your changes are not staged"
    else
        return
    fi

    repaired=
    echo "This run is a complete run that also includes the failed checks, because $reason."
}

# Runs the checks that failed on GitHub. They run even if the repair changed
# none of the files that they read.
run_failed_checks() {
    left_out=$SKIP
    export SKIP="$skipped"
    for check in $(echo "$failed_on_github" | tr ',' ' '); do
        if grep -Eq "id: $check([,}]|\$)" .pre-commit-config.yaml; then
            run "$check" --all-files --hook-stage manual
            left_out=$check,$left_out
        else
            echo "This script does not run the check \"$check\". If your computer can run it, run it by hand." |
                tee -a "$folder/by-hand.txt"
        fi
    done

    # pre-commit does not need to run the same checks a second time.
    export SKIP="$left_out"
}

# If the change cannot affect the Rust code, the function succeeds. The change
# starts at the commit where your branch left the main branch. If you gave
# --base, the change starts where your branch left that branch. After --repair,
# the change starts at the newest commit that you pushed and that passed every
# check. If the script cannot find that commit, the function fails. The function
# also fails if you use --full --dry-run on staged files that have already
# passed, because every check then runs again.
rust_code_is_unaffected() {
    [ "$full" = no ] || [ ! -e "$full_runs/$tree" ] || return 1
    start=${repaired:-$(start_of_branch)}
    [ -n "$start" ] || return 1
    git diff --quiet "$start" -- .pre-commit-config.yaml other-layouts || return 1
    python3 scripts/pick-checks.py "$start" --with-uncommitted ${repaired:+--repair} >"$folder/picked.txt" 2>/dev/null
    grep -qx 'skip_rust_steps=true' "$folder/picked.txt"
}

# If a check failed, names the failed checks and stops.
stop_after_a_failure() {
    [ "$status" -ne 0 ] || return 0
    failed=$(sed -n 's/\.\.\.*Failed$//p' "$folder/output.txt")
    echo
    if [ -z "$failed" ]; then
        echo "pre-commit could not run the checks. The output above gives the reason."
        exit 1
    fi

    echo "These checks failed:"
    echo "$failed" | sed 's/^/  /'
    [ -z "$1" ] || echo "$1"
    echo "The output above gives the reason for each one. After you fix them, run this script again."
    exit 1
}

# If only comments and documents changed since the last run in which every check
# passed, the function succeeds.
only_comments_changed() {
    [ -n "$last" ] || return 1
    python3 scripts/compare-without-comments.py "$last" "$tree"
}

# Lists the files that changed since the last run in which every check passed.
# If scripts/pick-checks.py cannot tell from these files which tests have to
# run, the function fails, and every test runs. The rules for picking tests are
# in that script, so that GitHub can use the same rules. If the staged files
# have passed before, `--full --dry-run` runs every test again. After --repair,
# the function lists the files that the repair changed.
list_changed_files() {
    if [ -n "$repaired" ]; then
        python3 scripts/pick-checks.py "$repaired" --files-for-script-tests "$tree" --repair >"$folder/changed.txt"
        return
    fi

    [ -n "$last" ] && [ "$last" != "$tree" ] || return 1
    [ "$full" = no ] || [ ! -e "$full_runs/$tree" ] || return 1
    python3 scripts/pick-checks.py "$last" --files-for-script-tests "$tree" >"$folder/changed.txt"
}

# Runs the tests that read one of the changed files, and the tests that always
# run.
run_tests_of_changed_files() {
    set --
    while IFS= read -r file; do
        set -- "$@" "$file"
    done <"$folder/changed.txt"
    run program-tests --hook-stage manual --files "$@"

    # A test can fail because of something other than a changed file, such as a
    # new version of a tool. Such a test runs again until it passes.
    [ -f "$failed_tests" ] || return 0
    while IFS="$tab" read -r id name; do
        if [ "$(result_of "$name")" = "(no files to check)Skipped" ]; then
            run "$id" --all-files --hook-stage manual </dev/null
        fi
    done <"$failed_tests"
}

# Prints the last result of the test with this name, such as `Passed`. If
# pre-commit later prints `Skipped` for a test that has already run, the
# function prints the earlier result. If pre-commit never named the test, the
# function prints an empty line.
result_of() {
    awk -v name="$1" '
        index($0, name "..") == 1 {
            new = substr($0, length(name) + 1)
            sub(/^\.*/, "", new)
            if (new !~ /Skipped$/ || result !~ /^(Passed|Failed)$/) result = new
        }
        END { print result }
    ' "$folder/tests.txt"
}

# Saves the ID and the name of each test that failed. If an earlier run saved a
# test, and the test has not passed in this run, the test stays on the list.
save_failed_tests() {
    awk -v OFS="$tab" '
        /\.\.Failed$/ { name = $0; sub(/\.\.\.*Failed$/, "", name); next }
        name && /^- hook id: / { print $4, name; name = "" }
    ' "$folder/tests.txt" >"$folder/failed.txt"
    if [ -f "$failed_tests" ]; then
        while IFS="$tab" read -r id name; do
            [ "$(result_of "$name")" = Passed ] || printf '%s\t%s\n' "$id" "$name"
        done <"$failed_tests" >>"$folder/failed.txt"
    fi

    sort -u "$folder/failed.txt" >"$failed_tests"
}

tab=$(printf '\t')
failed_tests=$(git rev-parse --absolute-git-dir)/failed-tests
tree=$(git write-tree) || exit 1
# Finds the last run in which every check passed. Reading the names from `ls` is
# safe here, because each name is a hash.
# shellcheck disable=SC2012
last=$(ls -t "$full_runs" 2>/dev/null | head -n 1)
skipped=${SKIP:-}
repaired=
passed_before=no
if [ -f "$full_runs/$tree" ] && [ "$dry_run" = no ] && [ -z "$(unstaged_files)" ]; then
    passed_before=yes
fi

python_message=
if [ "$passed_before" = no ] || [ $# -gt 0 ]; then
    use_python_of_github
    echo "The quick checks run first."
fi

if [ $# -gt 0 ]; then
    # Without --all-files, pre-commit moves your unstaged changes out of the way
    # until the run ends.
    run --all-files --hook-stage commit-msg --commit-msg-filename "$1"
fi

if [ "$passed_before" = yes ]; then
    stop_after_a_failure ""
    echo "Every check has already passed on the staged files, so no check of the files runs again."
    exit 0
fi

[ -z "$failed_on_github" ] || prepare_repair

# The script skips the comments-only hook, because that hook only prints
# comments for a reviewer to read.
export SKIP="comments-only,slow,rust-steps,program-tests,mutation-tests,$skipped"
run --all-files --hook-stage manual
export SKIP="$skipped"
stop_after_a_failure "The slow checks did not run."

if ! grep -q 'Passed$' "$folder/output.txt"; then
    echo "No check ran. This script runs the hooks with the stage \"manual\" in .pre-commit-config.yaml."
    exit 1
fi

echo
echo "The quick checks passed. Now the slow checks run."
run slow --all-files --hook-stage manual
if rust_code_is_unaffected; then
    echo "This run skips Clippy, the tests of the Rust code, and other slow checks, because your change cannot affect the Rust code."
    export SKIP="tests,$skipped"
else
    run rust-steps --all-files --hook-stage manual
fi

short=no
if [ "$full" = no ] && [ -z "$(unstaged_files)" ] && only_comments_changed; then
    short=yes
else
    # The mutation tests can take longer than all the other checks. The other
    # tests can run beside them, because the mutation tests work on a copy of
    # the files.
    pre-commit run --color never mutation-tests --all-files --hook-stage manual >"$folder/mutation-tests.txt" 2>&1 &
    mutation_tests=$!
    : >"$folder/tests.txt"
    [ -z "$failed_on_github" ] || run_failed_checks
    if [ -z "$(unstaged_files)" ] && list_changed_files; then
        echo "This run skips the tests that read none of the files that changed since ${repaired:-the last run in which every check passed}."
        echo "Beside each skipped test, pre-commit prints \"no files to check\"."
        run_tests_of_changed_files
    else
        run program-tests --all-files --hook-stage manual
    fi

    echo "The script now waits for the mutation tests of your Rust code."
    wait "$mutation_tests" || status=1
    [ "$dry_run" = yes ] || save_failed_tests
    tee -a "$folder/output.txt" <"$folder/mutation-tests.txt"
fi

stop_after_a_failure ""
echo
[ -z "$python_message" ] || echo "$python_message"
[ ! -f "$folder/by-hand.txt" ] || cat "$folder/by-hand.txt"

if [ -n "$skipped" ]; then
    echo "SKIP is set, so these checks did not run: $skipped"
fi

# If SKIP names only check-branch-size or check-tools, the script still saves
# the result. The reviewer also measures the size of the change. See
# docs/process/checks.md for when to skip that check. check-tools does not look
# at your change. If a tool is missing, the check that needs the tool still
# fails.
case $skipped in
    "" | check-branch-size | check-tools | check-branch-size,check-tools | check-tools,check-branch-size) ;;
    *)
        echo "The other checks passed. The result is not saved. Run this script again without SKIP."
        exit 0
        ;;
esac

unstaged=$(unstaged_files)
if [ -n "$unstaged" ]; then
    echo "Every check passed, but the script did not save the result. These files have changes that are not staged:"
    echo "$unstaged" | sed 's/^/  /'
    exit 0
fi

if [ "$(git write-tree)" != "$tree" ]; then
    echo "You staged a change while the checks ran. Run this script again."
    exit 1
fi

results=$full_runs
if [ "$short" = yes ]; then
    results=$short_runs
    echo "The slowest tests did not run, because only comments or documents changed since the last run in which every check passed."
    echo "You can ask for a review now. Before you push, run \`sh scripts/run-checks.sh --full\`."
fi

if [ -n "$repaired" ]; then
    results=$repair_runs
    echo "After you push, GitHub runs the checks that this run skipped."
fi

if [ "$dry_run" = yes ]; then
    echo "The checks passed on the staged files. Without --dry-run, the script would save the file $results/$tree."
    exit 0
fi

mkdir -p "$results" && : >"$results/$tree" || exit 1
echo "The checks passed on the staged files. The result is saved."
