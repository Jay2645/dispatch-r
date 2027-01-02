#!/bin/sh
# Tests scripts/run-checks.sh. The test makes a throwaway repository with a few
# made-up hooks and runs the script there. Install pre-commit
# (https://pre-commit.com) first. Then run the test from the repository root:
#
#     sh scripts/tests/slow/test-run-checks.sh

set -u
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_COMMON_DIR SKIP
# Before a push, pre-commit sets this variable for every hook.
unset PRE_COMMIT_TO_REF

root=$(pwd)
repo=$(mktemp -d)
trap 'rm -rf "$repo" "$repo-copy" "$repo-settings" "$repo-moved"' EXIT
failures=0

cd "$repo" || exit 2
git init -q .
mkdir scripts
cp "$root/scripts/compare-without-comments.py" "$root/scripts/pick-checks.py" "$root/scripts/run-unless-mvp.sh" scripts
cat >.pre-commit-config.yaml <<'END'
repos:
  - repo: local
    hooks:
      - {id: coupler, name: coupler, language: unsupported, entry: test ! -e uncoupled.txt, pass_filenames: false, always_run: true, fail_fast: true, stages: [manual]}
      - {id: roster, name: roster, language: unsupported, entry: test -e roster.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: horn, name: horn, language: unsupported, entry: missing-horn-tool, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: whistle, name: whistle, language: unsupported, entry: sh scripts/run-unless-mvp.sh echo toot, pass_filenames: false, always_run: true, verbose: true, stages: [manual]}
      - {id: bell, name: bell, language: unsupported, entry: echo ding, pass_filenames: false, always_run: true, verbose: true, stages: [manual]}
      - {id: printer, alias: comments-only, name: comments-only, language: unsupported, entry: echo all the comments, verbose: true, stages: [manual]}
      - {id: compiler, alias: slow, name: compiler, language: unsupported, entry: test ! -e broken.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: boiler, alias: rust-steps, name: boiler, language: unsupported, entry: test ! -e cracked.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: engine, alias: program-tests, name: engine, language: unsupported, entry: test ! -e stalled.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: tests, alias: program-tests, name: tests, language: unsupported, entry: test ! -e derailed.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: switch, alias: program-tests, name: switch, language: unsupported, entry: test ! -e jammed.txt, pass_filenames: false, files: ^scripts/switch, stages: [manual]}
      - {id: turntable, alias: mutation-tests, name: turntable, language: unsupported, entry: test ! -e stuck.txt, pass_filenames: false, always_run: true, stages: [manual]}
      - {id: message, name: message, language: unsupported, entry: grep -q Add, stages: [commit-msg]}
      - {id: caboose, name: caboose, language: unsupported, entry: grep -q roster, stages: [commit-msg]}
      - {id: edit, name: edit, language: unsupported, entry: grep -q loading cars.txt, pass_filenames: false, stages: [commit-msg]}
END
echo 'empty' >cars.txt
git add .
echo 'loading' >cars.txt
echo 'Add the roster' >good.txt
echo 'The roster' >bad.txt

fail() {
    echo "FAIL: $1"
    failures=$((failures + 1))
}

# `expect STATUS TEXT CASE [ARGUMENT] [ARGUMENT]` runs the script. The test
# fails unless the script exits with STATUS and prints TEXT.
expect() {
    said=$(sh "$root/scripts/run-checks.sh" ${4:+"$4"} ${5:+"$5"} 2>&1)
    status=$?
    if [ "$status" -ne "$1" ] || ! printf '%s\n' "$said" | grep -q "$2"; then
        fail "$3. The test expected status $1 and the text \"$2\". The script exited with status $status and printed: $said"
    fi
}

# `did_run CHECK` looks for the result of CHECK in the output of the last run.
did_run() { printf '%s\n' "$said" | grep -Eq "^$1\.+(Passed|Failed)$"; }

# The checks `roster` and `horn` fail here. If the last run left out a quick
# check or started a slow check, the function `all_quick_checks_ran` reports a
# failure.
all_quick_checks_ran() {
    for check in roster horn bell; do
        did_run "$check" || fail "$1: the quick check $check did not run"
    done

    ! did_run compiler || fail "$1: a slow check ran"
    ! did_run boiler || fail "$1: a check of the Rust code ran"
    ! did_run engine || fail "$1: a slow test ran"
}

# `is_on_the_list CHECK` looks for CHECK in the list of failed checks that the
# last run printed.
is_on_the_list() { printf '%s\n' "$said" | grep -qx "  $1" || fail "the list of failed checks leaves out $1"; }

expect 1 'The slow checks did not run' "two quick checks fail" good.txt
all_quick_checks_ran "two quick checks fail"
is_on_the_list roster
is_on_the_list horn
expect 1 'message.*Failed' "a bad message and two quick checks fail" bad.txt
all_quick_checks_ran "a bad message and two quick checks fail"
did_run caboose || fail "a message check did not run after another message check had failed"
is_on_the_list message
is_on_the_list roster
is_on_the_list horn

# The check `coupler` has the setting `fail_fast`.
touch uncoupled.txt
expect 1 '^  coupler$' "a check with the setting fail_fast fails"
! did_run roster || fail "a check with the setting fail_fast failed, and another check still ran"
rm uncoupled.txt

touch roster.txt
expect 1 'missing-horn-tool' "a tool that is not installed"
export SKIP=horn
expect 0 'roster.*Passed' "every check passes"
export PRE_COMMIT_COLOR=always
expect 0 'roster.*Passed$' "the settings ask pre-commit for colors"
unset PRE_COMMIT_COLOR
expect 0 'horn.*Skipped' "a check that the caller skips"
branch=$(git symbolic-ref HEAD)
git symbolic-ref HEAD refs/heads/mvp/cars
expect 0 '^toot$' "every check runs on an MVP branch too"
git symbolic-ref HEAD "$branch"
expect 0 'comments-only.*Skipped' "the hook that only prints comments"
expect 0 'message.*Passed' "a good message" good.txt
expect 0 'edit.*Passed' "a file with an edit that is not staged stays as it is" good.txt
expect 1 'message.*Failed' "a bad message" bad.txt

expect 1 'These checks failed:.*' "a list of the failed checks" bad.txt
expect 1 '^  message$' "the name of a failed check" bad.txt
! did_run compiler || fail "a slow check ran after the check of the message had failed"

# `saved` and `not_saved` look for the saved result of the files that are staged
# now.
result() { echo ".git/review-records/passed-checks/$(git write-tree)"; }
saved() { [ -f "$(result)" ] || fail "$1: the script did not save the result"; }
not_saved() { [ ! -e "$(result)" ] || fail "$1: the script saved the result"; }

git add .
expect 0 'did not run: horn' "a check that SKIP leaves out"
not_saved "a check that SKIP leaves out"

export SKIP=
expect 1 '^  horn$' "every file is staged and a tool is not installed"
not_saved "a failed check"

sed -i.old '/id: horn/d' .pre-commit-config.yaml && rm .pre-commit-config.yaml.old
git add .
echo 'unloading' >>cars.txt
expect 0 'cars.txt' "an edit that is not staged"
not_saved "an edit that is not staged"

git add .
echo 'new' >new.txt
expect 0 'new.txt' "a new file that is not staged"
not_saved "a new file that is not staged"

rm new.txt
expect 0 'would save the file' "a dry run" --dry-run
not_saved "a dry run"
expect 0 'saved' "every file is staged"
saved "every file is staged"

echo 'unloading again' >>cars.txt
git add .
not_saved "an edit after the checks"

export SKIP=check-branch-size
expect 0 'did not run: check-branch-size' "SKIP names only check-branch-size"
saved "SKIP names only check-branch-size"
touch hopper.txt
git add .
export SKIP=check-tools,horn
expect 0 'did not run: check-tools,horn' "SKIP names check-tools and another check"
not_saved "SKIP names check-tools and another check"
export SKIP=check-tools,check-branch-size
expect 0 'did not run: check-tools' "SKIP names check-tools and check-branch-size"
saved "SKIP names check-tools and check-branch-size"
export SKIP=

# The made-up hook `measure` prints the commit that the size check starts from.
cp .pre-commit-config.yaml "$repo-settings"
cat >>.pre-commit-config.yaml <<'END'
      - id: measure
        name: measure
        language: unsupported
        entry: sh -c 'echo "from ${CHANGE_BASE:-main}"'
        pass_filenames: false
        always_run: true
        verbose: true
        stages: [manual]
END
commit() { git -c user.name=test -c user.email=test@example.invalid commit -q "$@"; }
commit -m "The main branch"
git update-ref refs/remotes/origin/main HEAD
mkdir -p crates/caboose/src
seq 401 | sed 's|^|// Car |' >crates/caboose/src/lib.rs
git add crates
commit -m "The first pull request"
first=$(git rev-parse HEAD)
git update-ref refs/remotes/origin/first HEAD
expect 0 "^from $first$" "a change with no commit yet" --base first
commit --allow-empty -m "The second pull request"
expect 0 "^from $first$" "a branch that builds on another branch" --base first
expect 0 '^from main$' "a branch that builds on the main branch"
export CHANGE_BASE=roster
expect 0 '^from main$' "CHANGE_BASE was set before the script started"
unset CHANGE_BASE
expect 2 'left the branch "caboose"' "a branch that origin does not have" --base caboose
git update-ref "refs/remotes/origin/$(git branch --show-current)" HEAD
expect 2 'You are on the branch' "the branch that the person works on" --base "$(git branch --show-current)"
git update-ref refs/remotes/origin/upper "$(git -c user.name=test -c user.email=test@example.invalid commit-tree -p HEAD -m "The third pull request" "HEAD^{tree}")"
expect 2 'has all your commits and more' "a branch that builds on this one" --base upper
expect 2 'left the branch ""' "no branch after the option" --base
expect 2 'does not use "--full"' "an option after the message file" good.txt --full
expect 2 'does not have the option "--fast"' "an option that does not exist" --fast

# The next lines run the real hook check-branch-size.
cp "$root/scripts/check-change-size.py" scripts
measure_size() { pre-commit run check-branch-size --config "$root/.pre-commit-config.yaml" --all-files --hook-stage manual; }
! measure_size >/dev/null || fail "the size check did not count the lines of the first pull request"
CHANGE_BASE=$first
export CHANGE_BASE
said=$(measure_size) || fail "the size check counted the lines of the first pull request. It printed: $said"
unset CHANGE_BASE

# The next lines run the command of the real hook check-untested-lines with a
# script that prints its arguments.
echo 'import sys; print("arguments:", *sys.argv[1:])' >scripts/check-untested-lines.py
command=$(sed -n 's/^ *entry: \(.*check-untested-lines\.py .*\)$/\1/p' "$root/.pre-commit-config.yaml")
[ "$(eval "$command")" = "arguments:" ] || fail "without a base, check-untested-lines got an argument"
[ "$(CHANGE_BASE=$first && export CHANGE_BASE && eval "$command")" = "arguments: $first" ] ||
    fail "check-untested-lines did not get the base"
rm -r crates scripts/check-change-size.py scripts/check-untested-lines.py
mv "$repo-settings" .pre-commit-config.yaml
git add .

touch broken.txt stalled.txt
expect 1 '^  engine$' "a slow check and a slow test fail"
expect 1 '^  compiler$' "a slow check and a slow test fail"
rm broken.txt stalled.txt
touch stuck.txt
expect 1 '^  turntable$' "a mutation test fails"
rm stuck.txt

# `ran_short` fails the test if the last run included the slowest tests.
# `ran_in_full` fails the test if the last run skipped them. Both functions also
# check which result the script saved.
short_result() { echo ".git/review-records/passed-without-slow-tests/$(git write-tree)"; }
ran_short() {
    ! did_run engine || fail "$1: the slow tests ran"
    ! did_run turntable || fail "$1: the mutation tests ran"
    [ -f "$(short_result)" ] || fail "$1: the script did not save the result of the short run"
    not_saved "$1"
}
ran_in_full() {
    did_run engine || fail "$1: the slow tests did not run"
    did_run turntable || fail "$1: the mutation tests did not run"
    [ ! -e "$(short_result)" ] || fail "$1: the script saved the result of a short run"
    saved "$1"
}

printf '#!/bin/sh\n# Loads a car.\necho load\n' >load.sh
git add .
expect 0 'load.sh has changes outside its comments' "a new script"
ran_in_full "a new script"

sed -i.old 's/Loads a car/Loads one car/' load.sh && rm load.sh.old
git add .
expect 0 'run-checks.sh --full' "a changed comment"
ran_short "a changed comment"
touch broken.txt
expect 1 '^  compiler$' "if a comment changed, the checks that read comments still run"
rm broken.txt

sed -i.old 's/Loads one car/Loads two cars/' load.sh && rm load.sh.old
git add .
expect 0 'saved' "a second changed comment"
ran_short "a second changed comment"

# `check_push STATUS CASE` asks whether the last commit may be pushed.
check_push() {
    said=$(sh "$root/scripts/run-checks.sh" --check-push 2>&1)
    status=$?
    [ "$status" -eq "$1" ] || fail "$2. The test expected status $1. The script exited with status $status and printed: $said"
}

commit -m "Two cars"
check_push 1 "a push after a short run"
export PRE_COMMIT_TO_REF=0000
check_push 1 "a commit that does not exist"
unset PRE_COMMIT_TO_REF
expect 0 'engine.*Passed' "a full run after a short run" --full
saved "a full run after a short run"
check_push 0 "a push after a full run"

sed -i.old 's/echo load/echo unload/' load.sh && rm load.sh.old
git add .
expect 0 'load.sh has changes outside its comments' "a changed command"
ran_in_full "a changed command"

sed -i.old 's/echo unload/echo load/' load.sh && rm load.sh.old
echo '# An older command' >>load.sh
git add .
expect 0 'load.sh has changes outside its comments' "a command from an older run"
ran_in_full "a command from an older run"

echo '# Three cars' >>load.sh
expect 0 'engine.*Passed' "a changed comment that is not staged"
git add .
commit -m "Three cars"
check_push 0 "a push of files that the script never checked"

# The made-up hook `switch` reads the files whose names start with
# scripts/switch. The function `reused` reports a failure if `switch` ran. The
# function `ran_again` reports a failure if `switch` was skipped. Both functions
# stage every file first.
reused() {
    git add .
    expect 0 'switch.*Skipped' "$1" "${2:-}"
    ran_in_full "$1"
}
ran_again() {
    git add .
    expect 0 'switch\.*Passed' "$1" "${2:-}"
    ran_in_full "$1"
}

# The function `runs_nothing` reports a failure if a check ran.
runs_nothing() {
    expect 0 'has already passed on the staged files' "$1" "${2:-}"
    ! printf '%s\n' "$said" | grep -Eq '\.(Passed|Failed|Skipped)$' || fail "$1: a check ran"
}

mkdir -p crates docs/process
echo 'fn load() {}' >crates/load.rs
echo 'echo left' >scripts/switch.sh
ran_again "a new file that the test reads"
echo 'fn unload() {}' >>crates/load.rs
reused "a change to a file that the test does not read"
runs_nothing "files that have passed"
runs_nothing "a full run on files that have passed" --full
expect 0 'switch\.*Passed' "a full dry run on files that have passed" --full --dry-run
expect 0 'message.*Passed' "a good message and files that have passed" good.txt
! did_run engine || fail "a good message and files that have passed: a slow test ran"
expect 1 'message.*Failed' "a bad message and files that have passed" bad.txt
echo 'echo right' >"scripts/switch old.sh"
ran_again "a file name with a space"
echo 'fn slow() {}' >>crates/load.rs
reused "one more change to a file that the test does not read"
sed -i.old '$d' crates/load.rs && rm crates/load.rs.old
git add .
runs_nothing "files that passed before the last run"
echo 'fn couple() {}' >>crates/load.rs
echo 'echo right' >>scripts/switch.sh
ran_again "a change to two files, and the test reads one of them"
rm scripts/switch.sh
ran_again "a deleted file that the test read"
echo 'fn brake() {}' >>crates/load.rs
echo 'How to review' >docs/process/review.md
ran_again "a document that several tests read"
mkdir -p .github
echo 'What changed?' >.github/pull_request_template.md
ran_again "a document in a hidden folder"
echo 'How to load a car' >README.md
reused "a document that no test reads" --full
echo 'fn stop() {}' >>crates/load.rs
echo 'empty again' >>cars.txt
ran_again "a file in a place that the script does not know"

# If `switch` fails, the script must not skip it the next time.
echo 'echo stuck' >scripts/switch.sh
touch jammed.txt
git add .
expect 1 '^  switch$' "the test fails"
echo 'fn whistle() {}' >>crates/load.rs
git add .
expect 1 '^  switch$' "the test failed, and then a file changed that the test does not read"
rm jammed.txt
ran_again "the test passes again"
[ "$(printf '%s\n' "$said" | grep -c '^switch.*Passed$')" -eq 1 ] || fail "a test that had failed ran twice in one run"

# Here `switch` fails because of a file that is not in its `files` setting.
touch jammed.txt
echo 'more' >>cars.txt
git add .
expect 1 '^  switch$' "the test fails because of a file that its setting does not name"
rm jammed.txt
sed -i.old '$d' cars.txt && rm cars.txt.old
echo 'fn hump() {}' >>crates/load.rs
git add .
export SKIP=switch
expect 0 'did not run: switch' "SKIP names the test that failed"
export SKIP=
expect 0 'switch\.*Passed' "a test that failed runs again after an unrelated change"
echo 'fn coast() {}' >>crates/load.rs
reused "the failed test has passed again"

echo '// The end' >>crates/load.rs
git add .
expect 0 'run-checks.sh --full' "a comment in a file that the test does not read"
ran_short "a comment in a file that the test does not read"
expect 0 'switch.*Skipped' "a full run after a short run can skip the test" --full
did_run engine || fail "the full run after a short run skipped a test that always runs"

echo 'fn coast() {}' >>crates/load.rs
git add .
echo 'a note' >note.txt
expect 0 'switch\.*Passed' "a file that is not staged"
rm note.txt
commit -m "Reuse a test"

# The made-up hooks `boiler` and `tests` stand for the slow checks of our Rust
# (https://www.rust-lang.org/) code. The function `rust_checked` reports a
# failure if one of them was skipped. The function `rust_skipped` reports a
# failure if one of them ran, or if the script skipped the other tests too.
rust_checked() {
    expect 0 'boiler\.*Passed' "$@"
    did_run tests || fail "$1: the tests of the Rust code did not run"
}
rust_skipped() {
    expect 0 'cannot affect the Rust code' "$@"
    ! did_run boiler || fail "$1: a check of the Rust code ran"
    ! did_run tests || fail "$1: the tests of the Rust code ran"
    did_run engine || fail "$1: the other tests did not run"
}
# If the staged files have passed before, the script skips every slow test.
# After the function `edit_script` stages a new edit, the slow tests run again.
edit_script() {
    echo 'echo couple' >>scripts/switch.sh
    git add .
}
# This line makes the last commit the newest one on the main branch of `origin`.
git update-ref refs/remotes/origin/main HEAD
rust_checked "nothing changed since main"
echo 'echo left' >>scripts/switch.sh
rust_skipped "a script with an edit that is not staged"
git add .
rust_skipped "a staged script"
saved "a run without the checks of the Rust code"
rust_checked "a full dry run on files that have passed" --full --dry-run
echo 'fn steam() {}' >crates/steam.rs
rust_checked "a new crate file that is not staged"
git add crates
rust_checked "a staged crate file"
touch cracked.txt
expect 1 '^  boiler$' "a check of the Rust code fails"
rm cracked.txt
commit -m "Steam"
git update-ref refs/remotes/origin/steam HEAD
edit_script
rust_checked "an earlier commit of the branch changed a crate"
edit_script
rust_skipped "the branch below this one changed a crate" --base steam
cp .pre-commit-config.yaml "$repo-settings"
echo '# The end' >>.pre-commit-config.yaml
rust_checked "the settings of the checks changed" --base steam
mv "$repo-settings" .pre-commit-config.yaml
mkdir other-layouts
echo 'yard' >other-layouts/yard.xml
git add .
rust_checked "a railroad that the tests read changed" --base steam
rm -r other-layouts
git add .
git update-ref refs/remotes/origin/main HEAD
edit_script
rust_skipped "main has the crate too"
edit_script
rust_skipped "a full run on new files" --full
git update-ref -d refs/remotes/origin/main
edit_script
rust_checked "a clone without the main branch of origin"
edit_script
mv scripts/pick-checks.py picks.py
rust_checked "the script that picks the checks is missing"
mv picks.py scripts/pick-checks.py
commit -m "The checks of the Rust code"

# This test reads our real settings. If a hook there has the alias
# `program-tests`, its settings have to include `files` or `always_run`. GitHub
# (https://github.com/) does not run the hooks that include the settings of
# `slow-check`, so those hooks must not have a `files` setting.
awk '
    function check_hook() {
        if (tests && (files ? always : !always && !runs)) { print "The hook " id " needs either `files` or `always_run`, and not both."; bad = 1 }
        if (id == "check-untested-lines" && always) found++
        if (id == "check-private-terms" && !tests && runs) found++
    }
    /^ *- / && /(id:|<<:|&slow-check)/ { check_hook(); id = ""; tests = files = always = runs = 0 }
    /^ *(- )?id: / { id = $NF }
    /^ *alias: program-tests$/ { tests = 1 }
    /^ *files: / { files = 1 }
    /<<: \*slow-check$/ { always = 1 }
    /^ *always_run: true$/ { runs = 1 }
    END { check_hook(); exit bad || found != 2 }
' "$root/.pre-commit-config.yaml" || fail "a hook in .pre-commit-config.yaml could be skipped by mistake"

# All worktrees of a repository share the saved results.
rm -r .git/review-records/passed-checks
git worktree add -q "$repo-copy" 2>/dev/null
cd "$repo-copy" || exit 2
expect 0 'saved' "a second worktree"
cd "$repo" || exit 2
saved "a second worktree"

# The made-up hook `python` prints the folder of the Python
# (https://www.python.org/) that runs it. `use_python VERSION` makes VERSION the
# version that GitHub uses.
mkdir -p .github/workflows tools
touch tools/requirements-dev.txt
use_python() {
    printf 'env:\n  PYTHON_VERSION: "%s"\n' "$1" >.github/workflows/ci.yml
    git add .
}
cp .pre-commit-config.yaml "$repo-settings"
cat >>.pre-commit-config.yaml <<'END'
      - id: python
        name: python
        language: unsupported
        entry: python3 -c 'import sys; print("python is in", sys.prefix)'
        pass_filenames: false
        always_run: true
        verbose: true
        stages: [manual]
END
version=$(python3 -c 'import sys; print("%d.%d" % sys.version_info[:2])')
use_python "$version"
expect 0 "^python is in $(git rev-parse --absolute-git-dir)/python-$version\$" "the computer has the version of Python that GitHub uses"
installed() { printf '%s\n' "$said" | grep -q "installs the packages"; }
expect 0 '^python is in ' "a second run with the same packages" --dry-run
! installed || fail "a second run installed the same packages again"
mv "$repo" "$repo-moved"
cd "$repo-moved" || exit 2
expect 0 "^python is in $(git rev-parse --absolute-git-dir)/python-$version\$" "someone moved the clone" --dry-run
installed || fail "someone moved the clone, and the script did not install the packages again"
mv "$repo-moved" "$repo"
cd "$repo" || exit 2
echo 'no-such-package==1.0' >tools/requirements-dev.txt
git add .
PIP_NO_INDEX=1
export PIP_NO_INDEX
expect 0 "could not install the packages" "the packages do not install"
! printf '%s\n' "$said" | grep -q "^python is in $(git rev-parse --absolute-git-dir)/" || fail "the checks used a Python without its packages"
unset PIP_NO_INDEX
use_python 2.0
expect 0 "does not have Python 2.0" "the computer does not have the version of Python that GitHub uses"
saved "the computer does not have the version of Python that GitHub uses"
[ "$(printf '%s\n' "$said" | grep -c "does not have Python 2.0")" -eq 2 ] ||
    fail "the script did not repeat the message about Python at the end"
echo 'name: checks' >.github/workflows/ci.yml
git add .
expect 0 "does not name a version of Python" "ci.yml names no version of Python"
mv "$repo-settings" .pre-commit-config.yaml
rm -r .github/workflows tools
git add .

sed -i.old 's/stages: \[manual\]/stages: [pre-push]/' .pre-commit-config.yaml && rm .pre-commit-config.yaml.old
git add .
expect 1 'No check ran' "no check runs"
not_saved "no check runs"

# `answer STATUS TEXT CASE TREE` asks whether the checks passed on TREE. Here
# the shell reads the script from standard input.
answer() {
    said=$(sh -s -- --has-passed "$4" <"$root/scripts/run-checks.sh" 2>&1)
    status=$?
    if [ "$status" -ne "$1" ] || ! printf '%s\n' "$said" | grep -q "$2"; then
        fail "$3. The test expected status $1 and the text \"$2\". The script exited with status $status and printed: $said"
    fi
}

passed=$(git rev-parse 'HEAD^{tree}')
answer 0 '^$' "the checks passed on the files" "$passed"
mkdir -p .git/review-records/passed-without-slow-tests
touch .git/review-records/passed-without-slow-tests/roster
answer 0 '^$' "a short run passed on the files" roster
answer 1 'sh scripts/run-checks.sh' "the checks have not passed on the files" "$(git write-tree)"
answer 2 'Give the hash' "no hash" ""
expect 2 'Give the hash' "no hash after the option" --has-passed
cd / || exit 2
answer 128 'not a git repository' "a folder outside a clone" "$passed"
cd "$repo" || exit 2

echo 'repos: roster' >.pre-commit-config.yaml
git add .
expect 1 'could not run the checks' "a settings file that pre-commit cannot read"

[ "$failures" -eq 0 ] || exit 1
echo "test-run-checks: ok"
