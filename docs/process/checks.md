# Checks

This page lists Dispatch-R's checks and the commands that run them on your own
machine. Some checks run on every change, and some run every night. People start
the rest by hand. Most of the rules that the checks enforce are in
[CONTRIBUTING.md](../../CONTRIBUTING.md) and [CODE_QUALITY.md](../../CODE_QUALITY.md).
The rest are stated below.

[GitHub](https://github.com/) runs the automatic checks on every pull request.
The run on GitHub also fails if the compiler gives any warning while it builds
the code or the tests. You can run the checks earlier on your own machine, but
you do not have to. If you keep a private word list, run the checks yourself.
GitHub does not have your list.

A pull request runs only the checks that its change can affect. For example, a
change to a document does not start the tests of the program, and a change to a
script of ours does not build the web page. The merge queue also skips the
checks that a change cannot affect. The script `scripts/pick-checks.py` decides
which checks run. It has a table of the files that each check reads, and it asks
[Cargo](https://doc.rust-lang.org/cargo/) which crates use the changed crate. If
a changed file is not in the table, every check runs. To see which checks your
branch needs, and why, run this command:

```sh
python3 scripts/pick-checks.py "$(git merge-base origin/main HEAD)" --pull-request
```

Some checks run on every pull request. They look at wording, spelling, formatting,
links, passwords, and text copied from [JMRI](https://www.jmri.org/).

Most tests of our scripts run only after a change to a file that they read. Each
test names those files in its `files` setting in `.pre-commit-config.yaml`.
GitHub runs all these tests on the main branch. On a pull request and in the merge
queue, GitHub also runs them all in these cases:

- The change deletes a file.
- The change edits a file that several of the tests read, such as this project's
  [review rules](review.md).
- The change edits a file that decides which checks run, such as
  `.pre-commit-config.yaml` or a workflow.
- The change edits `tools/requirements-dev.txt`, which has the versions of the tools
  that the tests use.
- The change edits a Markdown file in a hidden folder, or another type of file
  outside the places that `NAMED_BY_THE_TESTS` in `scripts/pick-checks.py` lists.
  A test may read such a file although its setting does not name the file.
- The change undoes an earlier one.

To list the changed files, run the command below. If every test has to run, the
command prints the reason instead:

```sh
python3 scripts/pick-checks.py "$(git merge-base origin/main HEAD)" --files-for-script-tests
```

If a pull request changes the code of a crate, two slow checks wait for the
merge queue. They are the build of the container image and the search for a
`rust-version` that is too high. They seldom fail. If you change the `Dockerfile`
or a script that the build of the image uses, the pull request still builds the
image. If you change the `Cargo.toml` of a crate or the script of the search, the
pull request still does the search.

After a merge, GitHub runs the checks in `.github/workflows/ci.yml` on the main
branch. These runs take turns. If more commits reach the main branch during a run,
the next run takes only the newest one. A run on the main branch also does the
checks that a pull request can skip, so it can find a mistake that got through
because a needed check was skipped. The following checks do not run after a merge:

- the checks that need a pull request
- the checks that can fail although nobody changed our files, such as the check
  for known security problems
- the mutation tests of all the code

The nightly run has the checks that can fail although nobody changed our files, and
the mutation tests of all the code. It also lists the checks that failed at random.

The last known good commit is the newest commit on the main branch that passed the
checks in `.github/workflows/ci.yml`. If the newest run on the main branch failed,
one of the commits after the last known good commit probably broke the branch. To
print the hash of the last known good commit, install [gh](https://cli.github.com/)
and sign in with `gh auth login`. Then run this command in your clone:

```sh
gh run list --workflow ci.yml --branch main --event push --status success --limit 1 --json headSha --jq '.[0].headSha'
```

If a check starts to read another file, or if you add a new type of file, edit
the tables in `scripts/pick-checks.py`. If a job uses a script or a document,
and a change to that file would not start the job,
`scripts/tests/test-pick-checks.py` fails. It also fails if a Markdown file is
in none of the tables. The test cannot notice a job that reads a whole folder,
or one that builds the name of a file from parts.

`scripts/check-opened-files.py` can notice both, because it runs inside the jobs
on GitHub. At the end of most jobs, the script looks up which files the job has
read. If a change to one of these files would not start the job, the job fails,
and its message names the file. Add the job's check to the row of that file in
`scripts/pick-checks.py`. If a workflow lists its files under `paths:`, the
message asks you to add the file to that list instead. The script does not look
at the jobs `advisories`, `container`, `mutants-diff`,
`rust-version-not-too-high`, and `windows`, or at steps that run after every
change.

`scripts/tests/test-pick-checks.py` also looks at the files that the tests of our
scripts open. If a change to such a file would not start the test that opens it,
`scripts/tests/test-pick-checks.py` fails. The message asks you to add the file to a
`files` setting or to the list `READ_BY_A_TEST` in
`scripts/compare-without-comments.py`. If a test runs a script,
`scripts/tests/test-pick-checks.py` cannot notice the files that only the script
opens. It also cannot notice a file if the test puts the path together in an
unusual way. `scripts/tests/files_in_tests.py` lists the ways that it can read.

If the run on the main branch fails because a pull request skipped a check that it
needed, find the changed file that the check reads. Then correct the row of that
file in `scripts/pick-checks.py`, and add the file to the cases in the test. If the
run skipped a test of our scripts, add the file to the `files` setting of that test
instead.

First install [pre-commit](https://pre-commit.com) and a few other tools with
`pip install -r tools/requirements-dev.txt`. Then run the command below. It
builds the code, runs the tests, and runs most of the other checks:

```sh
sh scripts/run-checks.sh
```

To check a commit message too, save the message in a file and add the name of
the file to the command. Do not edit files during the run. If a file changes
while a check runs, pre-commit reports that the check failed.

If your computer has the version of [Python](https://www.python.org/) that
`.github/workflows/ci.yml` names, the checks run with that version. The first
run installs the packages in `tools/requirements-dev.txt` for that version, in a
folder inside the `.git` folder. That run needs the internet. If your computer
does not have that version, the command prints a message, and the checks run with
the Python that you have.

`scripts/check-tools.py` runs before the quick checks of your files. It looks
for the tools that the checks need, and it checks how much disk space is free.
If a tool is missing or too little disk space is free, `scripts/run-checks.sh`
prints what to do and stops at once. If you know that the checks can run anyway,
put `SKIP=check-tools` in front of the command. The descriptions of the checks
below link to the tools.

The quick checks run first. They look at wording, comments, and paths, among
other things. If a quick check fails, the other quick checks still run. The
command then names every quick check that failed, and stops. The slow checks run
after every quick check has passed. If a slow check fails, the other slow checks
still run.

At the end, the command names each check that failed. If you staged all your
changes and every check passed, the command records that the staged files passed.
If you stage another edit, run the command again. The script that writes a
review brief looks for this record. To look for it yourself, run
`sh scripts/run-checks.sh --has-passed HASH`. HASH is the hash that
`git write-tree` prints. If `SKIP` names a check, the command prints that the
check did not run. If `SKIP` names any check other than `check-branch-size` and
`check-tools`, the command saves no record.

A later run can skip the slowest tests. They are the tests of our programs, most
tests of our scripts, and the check for [Python](https://www.python.org/) lines
with no test. The run can also skip the mutation tests of our
[Rust](https://www.rust-lang.org/) code. All these tests have the alias
`program-tests` or `mutation-tests` in `.pre-commit-config.yaml`. The command
skips them if only comments and documents changed since the last run in which
every check passed. `scripts/compare-without-comments.py` finds out whether
anything else changed. If that script cannot find out, all these tests run. You
can ask for a review after a run that skipped the slowest tests. Before you
push those files, run the command with `--full`:

```sh
sh scripts/run-checks.sh --full
```

If every check has already passed on exactly the same files, you do not need
another run. The command then prints that and stops at once, even with `--full`.
If you gave it a commit message, it still checks the message. If you have
installed a new version of a tool and want every check to run again, use
`--full --dry-run`.

A check can pass on your computer and fail on GitHub after you push. If your
branch changes only tools and pages for working on the project, the repair needs
only a short run. Stage the repair, and give the command the ID of the check that
failed. The ID is in `.pre-commit-config.yaml`. If several checks failed, put
commas between the IDs:

```sh
sh scripts/run-checks.sh --repair check-roadmap-tests
```

This run includes the quick checks, the checks that failed, the slow checks that
the repair can affect, and the checks that GitHub does not run. GitHub runs its
own checks again after you push. If you give the name of a check that the
command does not have, such as `windows`, the command prints a message. If your
computer can run that check, run it yourself. To find out what the repair
changed, the command looks for the newest commit that you pushed and that passed
every check. If there is no such commit, the command does a complete run as with
`--full`, and adds the checks that failed. It also does so if your branch
changes anything else, such as the program. `scripts/find-shipping-files.py`
decides that.

If your change cannot affect the Rust code, the command also skips the checks
below, even with `--full`. An example is a change to only one of our scripts.
These are the checks:

- [Clippy](https://github.com/rust-lang/rust-clippy)
- the tests of our programs (the hook `tests`)
- the tests of the examples in the doc comments
- the build of the crates that the web page uses
- the build of the documentation
- the build of each Cargo feature by itself

`scripts/pick-checks.py` looks at both the committed and the uncommitted changes
on your branch. GitHub uses the same script, so a pull request skips these
checks for the same reason. If the script is wrong about a file, GitHub still
runs the skipped checks on the main branch. On your computer, the command runs
all these checks in each of these cases:

- You changed `.pre-commit-config.yaml`, because that file holds the commands.
- You changed a file in `other-layouts/`, because the tests of our programs read
  the layouts that you have downloaded there.
- You used `--full --dry-run`, and the staged files have already passed.
- git cannot find the commit where your branch started. For example, your clone
  does not have the main branch of `origin`.

Even with `--full`, `scripts/run-checks.sh` can skip some tests of our scripts.
It skips such a test if none of the files that the test reads changed since the
last run in which every check passed. Each test names those files in its `files`
setting in `.pre-commit-config.yaml`. If one of the slowest tests has no such
setting, or if GitHub never runs that test, the test runs every time the others
run. If your change cannot affect the Rust code, the command still skips the
hook `tests`. If a test of our scripts failed, the command runs the test again
until it passes, even if its files did not change. If no check fails, the
command records that every check passed, even if it skipped some of these tests.
The hook `every-check-ran` then lets an LLM agent push the files. The command
looks only for changed files, so it can skip a test after you install a new
version of a tool such as Python. If a `files` setting leaves out a file that a
test reads, GitHub can also skip the test by mistake on a pull request and in
the merge queue. GitHub runs every test of our scripts on the main branch, so a
failure would still show there.

If an LLM agent pushes, and the last run on the pushed files skipped the slowest
tests, the hook `every-check-ran` refuses the push.

The command leaves out these checks of a pull request:

- the checks that need a browser, a container, or another operating system
- the size of the web page, and the WebAssembly features that the page uses
- the check for known security problems in our crates
- the check for complicated code that the tests do not reach
- the report on patterns that LLMs often write
- the report on changed test assertions and new skipped tests
- the wording check of the pull request's description
- the list of the protected files that you changed
- the check that [JMRI](https://www.jmri.org/) can open a layout that
  Dispatch-R saved
- the check for text copied from JMRI
- the speed tests, and the builds with older versions of
  [Rust](https://www.rust-lang.org/)

The command also measures the size of your branch, starting from the main
branch. If the owner approved a large change, run the command with
`SKIP=check-branch-size` in front.

If your branch starts from the branch of another pull request, add `--base` and
the name of that branch to the command. The command then measures only the lines
that you changed on top of that branch. It also looks for Python and Rust lines
with no test only among those lines. The other branch has to be on `origin`.
Fetch the branch, and then run the command:

```sh
git fetch origin BRANCH
sh scripts/run-checks.sh --base BRANCH
```

If you change a screen, also run the
[screen check](../../tools/screen-check/README.md). It needs
[Python](https://www.python.org/) and the browsers that the README names.

If an LLM agent pushes a branch that can change the web page, the hook
`check-page-in-firefox` builds the page and checks it in
[Firefox](https://www.firefox.com/). If the page does not build, or if Firefox
shows a problem, the hook refuses the push. The first run takes about four
minutes, and a later run takes two to three. To check your staged files earlier,
run this command:

```sh
python3 scripts/check-page-in-firefox.py
```

If the files of the page have not changed since they passed, the hook does not
check the page again. The script checks fewer window sizes and themes than
GitHub does. If the script cannot install Firefox or the build tools, it prints
the reason, and the push goes on. The script installs packages, so it works only
if you run it as root on an x86-64 computer with
[Ubuntu](https://ubuntu.com/) 24.04. On any other computer, the script prints
that it did not check the page, and the push goes on.

The automatic checks also keep the code easy to read. Each of these can be run
on its own from the repository root:

- Rust: `cargo clippy --workspace --all-targets` also warns about functions
  that are too long, too tangled, or nested too deeply (limits in `clippy.toml`),
  about names that would fit any variable, such as `tmp`, about errors that are dropped, about
  a `sleep`, and about leftover `dbg!` and `println!` in library code.
  If a test waits for the server without the function `assert_exit_code`, clippy
  warns too. That function also checks the exit code.
- Python, everywhere in the repository: `pip install -r tools/requirements-dev.txt`,
  then [ruff](https://docs.astral.sh/ruff/)'s `pre-commit run ruff-check --all-files` and
  `pre-commit run ruff-format --all-files` (limits and rules in `ruff.toml`,
  including early-exit style, print, and security rules) and
  `vulture tools/ scripts/ agent-workflow/ --min-confidence 80 --exclude node_modules` (unused code,
  [vulture](https://github.com/jendrikseipp/vulture)).
- JavaScript in `tools/`: after `npm ci --prefix tools/screen-check/lint`,
  `npx --prefix tools/screen-check/lint eslint --config tools/screen-check/lint/eslint.config.mjs --suppressions-location tools/screen-check/lint/eslint-suppressions.json tools/screen-check/js`
  and `npx --prefix tools/screen-check/lint prettier --check "tools/screen-check/js/*.js" "tools/screen-check/js/init/*.js" "tools/screen-check/lint/*.mjs"` (formatting)
  ([ESLint](https://eslint.org/), [Prettier](https://prettier.io/)). ESLint also
  refuses an `else` after a `return`, and a function that is too long, too tangled,
  or nested too deeply (limits in `tools/screen-check/lint/eslint.config.mjs`).
  `tools/screen-check/lint/eslint-suppressions.json` counts the older functions
  still to be split.
- Copy and paste: `npx --prefix tools/screen-check/lint jscpd` ([jscpd](https://github.com/kucherenko/jscpd)) fails if any block is duplicated.
  To look for copied steps in the workflows, run
  `npx --prefix tools/screen-check/lint jscpd --format yaml --min-tokens 50 .github/workflows`.
  To use a step again in the same
  workflow, give it a name with `&` and repeat it with `*`. If two workflows need
  the same commands, put them in a script.
- [Node](https://nodejs.org/) package licenses: `(cd tools/screen-check/lint && npx --no-install licensee --errors-only)`
  ([licensee](https://github.com/jslicense/licensee.js)) checks them against
  `tools/screen-check/lint/.licensee.json`.
- Private words: `python3 scripts/check-private-terms.py` refuses any
  file or file name that has a word from a private list of names, places, and
  addresses. The list is one word per line, below a line holding only `---`, in
  `docs/process/private-terms.local.md` or the file named by
  `DISPATCH_R_PRIVATE_TERMS`. The automatic checks do not have the list, so run
  this one yourself. If you work without an LLM agent and have no list, the
  command passes. If an LLM agent works in your clone, the command needs the
  list or the setting `dispatchr.noPrivateTerms`. If it finds neither, the
  command fails. If you keep no list and want to let the agent work, run
  `git config dispatchr.noPrivateTerms true`.
  `sh scripts/check-plain-text.sh` needs no list. It catches common slips, such
  as a link to a chat with an LLM. The commit hooks run both on the commit
  message too. The review looks for what both miss.
- Commit messages: the summary must open with a word such as "Add" or "Fix". The
  summary must end without a period. The reason for the change goes below a blank
  line. To check a message, save the message in a file. Then run
  `python3 scripts/check-commit-form.py FILE` for the form and
  `sh scripts/check-commit-wording.sh FILE` for the wording. Install
  [Vale](https://vale.sh/) yourself and run `pre-commit run vale-sync` before the
  first wording check. The copy of Vale that the commit hooks install works only
  inside the hooks. In an LLM agent's clone, the hooks run both commands on
  every message. The agent switches them on with `git config dispatchr.agent true`.
  The form check also reads the staged change. If a Cargo manifest, an
  npm manifest, or a requirements file asks for a package that is new to the
  repository, the message has to name the package. If the change edits an
  `at_most` limit of a benchmark, the message has to give a figure. With Python
  3.10, the check needs tomli, which `tools/requirements-dev.txt` installs. If
  you amend a commit, the check reads only the changes that you newly staged.
  An agent's message must also end with a paragraph of credits. The credits must
  name each model that wrote the change, in a line such as
  `Assisted-by: Claude Sonnet 5.6 Low`. The check refuses `Assisted-by: LLM`.
  For [Claude Code](https://claude.com/product/claude-code), the hook
  `name-models` adds these lines before the check reads the message. The hook
  reads each model and its effort from the log that Claude Code keeps for each
  session.
- Personal details: `python3 scripts/check-personal-details.py` refuses an e-mail
  address, an IPv4 address, a home folder, and a web address or login on a home
  network. Addresses reserved for examples pass, and so does `/home/someone`.
- Notes that text was replaced: [Vale](https://vale.sh/) refuses the usual wording of such notes
  (`.vale/DispatchR/HistoryNote.yml`).
- Links to other projects: Vale refuses the first mention of another project if
  the mention has no link. The rule reads documents. It also reads the comments
  in Rust, Python, JavaScript, shell, CSS, YAML, and TOML files. It reads the
  comments in Dockerfiles, `.dockerignore` files, and `.ftl` files too. The list of names
  is in `.vale/DispatchR/UnlinkedProject.yml`.
- Agent-only instructions: Vale refuses the usual wording of instructions for LLM
  agents in code and in documents for people (`.vale/DispatchR/AgentOnly.yml`).
  `.vale.ini` lists the documents that may have them.
- Warnings switched off: in Rust, [clippy](https://github.com/rust-lang/rust-clippy) accepts `#[expect(lint, reason = "...")]`
  but not `#[allow]`. For a warning about unused or unreachable code,
  [ast-grep](https://ast-grep.github.io/) refuses even `#[expect]`. In Python, `sh scripts/check-suppressions.sh` fails without
  a reason of three or more words beside every `# noqa`, either after its codes
  or on the line just above.
- Comments: `sh scripts/check-comments.sh` fails on banners, running commentary,
  the story of a change, commented-out code, empty to-dos, over-long comments,
  "id" written in prose, and doc comments that only repeat a name. ast-grep
  refuses emoji and decorative symbols in Rust, Python, and JavaScript comments.
  `python3 scripts/check-comment-density.py` (needs
  [rustloc](https://github.com/arthur-debert/rustloc) 0.29.0:
  `cargo install rustloc@0.29.0 --locked`) fails a crate of 1,000 code lines or
  more with far more comments than comparable crates of its type. See
  `scripts/comment-density/README.md` for how the comments are counted.
  `python3 scripts/check-comment-wrap.py` fails a comment line that runs
  past column 80 or is broken early. It reads Rust files, shell scripts, and
  workflows. Code blocks, tables, link definitions, and indented lines, other
  than a list item's, are kept as written.
- Old behavior: ast-grep refuses the `#[deprecated]` attribute in Rust code. It also
  refuses a function, type, or variable whose name contains `legacy`. Code
  that reads an old file format is named for the format. Vale refuses comments
  and documents about older versions of our own code
  (`.vale/DispatchR/OldBehavior.yml`).
- Spacing: `pre-commit run check-blank-lines --all-files` fails a multi-line
  `if`, `match`, or loop with no blank line before or after it.
- Repeated names: `pre-commit run check-repeated-names --all-files` fails if two
  types share too many field or variant names. The comment at the top of
  `scripts/check-repeated-names.py` gives the limits. If the check reports two
  types, see the comment at the top of `scripts/separate-types.toml`. With
  `--new-types`, the script lists the types that are new in a change or have a
  new set of names. Below each one, the script lists types that share names with
  it. The review brief has that list.
- Code structure: ast-grep refuses a Rust test whose
  only assertions are `is_ok()`, `is_some()`, or `!is_empty()`, and a Rust file
  that does not open with a `//!` comment. ast-grep refuses an `assert!` in library
  code. A failed assertion would crash the program. Only the crates listed in
  `.ast-grep/rules/crate-does-io.yml` may open files or network connections.
  ast-grep refuses code that does so in any other crate.
  In `crates/dispatchrr-server-shell/src`, ast-grep also refuses `fs::rename`
  and the `persist` function of the tempfile crate. Each of them can replace
  another program's file. Only the module that first checks the new name may
  call `fs::rename`.
  ast-grep also looks in `scripts/` for the common commands that delete, move, or
  overwrite files. It refuses a script that uses one of them and does not offer
  `--dry-run`. If a GitHub workflow starts again when someone edits or labels a
  pull request, ast-grep refuses a `concurrency` setting that can cancel a run.
  If a workflow also runs in GitHub's merge queue, ast-grep refuses a job or
  a step that needs a pull request and does not check for one.
  Anyone who copies our repository on GitHub can give a branch the same name as
  one of ours. If a workflow starts after another workflow (`workflow_run`) and
  a condition or a filter looks at the name of the branch, ast-grep refuses a
  job or a step that does not also check the repository. ast-grep cannot see a
  script that compares the name.
  `pre-commit run ast-grep --all-files` runs it on its own.
- Names: ast-grep reads the serde attributes in Rust. If an attribute spells a
  name in some other way than `snake_case`, ast-grep refuses it. If serde reads
  or writes the variant names of an enum that has no `rename_all`, ast-grep
  refuses the enum. ast-grep skips the `omrif` crate. The rule is in
  `CODE_QUALITY.md`, under "Shape".
- Words in page code: `cargo test -p dispatchrr-web-shell` reads the `rsx!` code
  in `crates/*/src`. If the text on a page is typed into the `rsx!` code, the test
  fails. People see or hear the words in attributes such as `aria_label`. If those
  words are typed into the `rsx!` code, the test fails too. The test cannot find
  words that come from other Rust code, such as a variable, a component's field,
  a `format!` call, or a `match`. The test in `crates/dispatchrr-web-shell/tests/home.rs`
  draws some screens. If the test of the `rsx!` code misses words on one of those
  screens, the test in home.rs finds them. A reviewer looks for missed words on
  the rest of the screens.
- Settings in the install guide: `cargo test -p dispatchrr-server --test install_guide`
  reads each settings example in `docs/install.md` with the code that reads the server's
  settings files. If the server would refuse an example, the test fails. In the
  comment after a setting, put only other values of that setting in quotation marks.
- Jobs: `scripts/jobs.toml` lists each job that a person can do and its test.
  `pre-commit run check-jobs --all-files` fails if a button is missing from the list,
  or if a job has no test. If you add a button, a field, an address of the server, or
  a type of change, write a test that starts the server and does the job. Then add
  the job to the list. The check cannot see a job that needs none of these, such as a
  new setting. Add such a job to the list too.
- `unsafe` code: the workspace's lints forbid it. `sh scripts/check-crate-lints.sh`
  fails if a crate does not use those lints. ast-grep refuses `unsafe` code too,
  in case someone edits the lints. A commit hook refuses `ast-grep-ignore`
  comments, because they tell ast-grep to skip the code below them. The "Safe
  Rust" section of `CONTRIBUTING.md` describes the only crates that may use
  `unsafe` code. To add one of these crates, copy the workspace's lints into its
  `Cargo.toml`. Then allow `unsafe` only at the places that need it. Add the path
  of that `Cargo.toml` to the `exempt` list in `scripts/check-crate-lints.sh`,
  and add the crate's folder to `ignores` in `.ast-grep/rules/unsafe-code.yml`.
- Crate licenses: `cargo deny check licenses` checks every crate in
  `Cargo.lock`, including the crates that a dependency pulls in, against the
  list in `deny.toml`. Whoever reviews a change looks at any change to
  `deny.toml`. `cargo deny` also checks known security advisories and where
  crates come from. If you installed `cargo-deny`, a git hook checks the bans,
  the sources, and the licenses. The hook runs when you push a change to a
  `Cargo.toml`, `Cargo.lock`, or `deny.toml`.
- Copied work: the commit hooks refuse a file with the license header of a GPL
  project, such as [JMRI](https://www.jmri.org/) or [DCC-EX](https://dcc-ex.com/),
  or with the package line of a JMRI Java file. They also refuse a crate, module,
  file, or folder named after JMRI or
  [DecoderPro](https://www.jmri.org/help/en/html/apps/DecoderPro/index.shtml),
  apart from the two crates made for JMRI, files in `docs/reference/`, and layout
  folders that end in `.jmri`.
  The hook `jmri-in-neutral-crates` refuses the word JMRI in most
  `dispatchrr-` crates. A comment above the hook in `.pre-commit-config.yaml`
  names the crates that may use the word.
  `python3 scripts/check-copied-text.py <clone of JMRI>` runs with JMRI 5.18 on
  every pull request, in the merge queue, and after a merge on the main branch.
  Every night, it runs with the newest code from JMRI's branch `master`. The script
  fails if one of our files has ten or more words in a row that are also in JMRI's
  code, sample scripts, help pages, or screen text.
- Crate settings: `sh scripts/check-crate-lints.sh` checks the settings of each
  crate. Every crate has to take each setting under `[workspace.package]` in
  `Cargo.toml` from the workspace. Every crate also has to set its own
  `rust-version`.
- Crate direction: `python3 scripts/check-architecture.py` fails if a
  stand-alone crate depends on a `dispatchrr-` crate.
- Wording: Vale checks text against our rules in `.vale/DispatchR` and against
  the published rules that `.vale.ini` turns on. It reads Markdown files. In Rust,
  Python, JavaScript, and shell files, it reads the comments and the strings. In
  the English `.ftl` files, which hold the texts of the screens, it reads the
  comments and the texts. In style sheets, YAML files, TOML files, Dockerfiles,
  and `.dockerignore` files, it reads the comments. In our Rust, Python, and shell
  tests, it skips the strings that are test data. Most rules read every type of
  file. For a few files, `.vale.ini` switches some rules off. The commit hooks
  install Vale. In an LLM agent's clone, the hooks also check the commit message
  against the same rules as our Markdown files. If the description of a pull
  request ends with an `Assisted-by:` line, or if [Claude
  Code](https://claude.com/product/claude-code) wrote the description, a job on
  [GitHub](https://github.com/) checks the description too
  (`.github/workflows/description.yml`). `pre-commit run vale-sync` fetches the
  grammars and published rules it needs, then `pre-commit run vale --all-files`
  runs it and the rules' own tests. `pre-commit run comments-only --hook-stage
  manual` refuses nothing: it prints the comments and messages of the staged
  code for the comment read in [review.md](review.md).
- Examples for the wording rules: `python3 scripts/check-wording-rule-tests.py`
  fails if one of our rules has no example that it must report, or no example
  that it must leave alone. It needs
  [PyYAML](https://pyyaml.org/), which `tools/requirements-dev.txt` installs.
- Wording rules for agents: some rules are only for LLM agents. `.vale.ini` sets
  each of those rules to warning, and Vale shows only errors by default. They
  include most of our own rules about how a sentence is built. They also include
  rules from the ai-tells and AvoidAIWriting packages, which find the writing
  habits of LLMs. The rules are checked only on what an agent wrote. In an LLM
  agent's clone, the hooks check the agent's commit messages and new lines. If
  one of them breaks a rule, the hooks refuse the commit. On a pull request, the
  GitHub job in `.github/workflows/description.yml` checks the lines of each
  commit that has an `Assisted-by:` line. It checks the description only if the
  description ends with that line or Claude Code wrote the description. To run
  the check yourself, use `python3 scripts/check-agent-wording.py FILE`.
- Reasons for a change: a reader cannot look up what the project's owner said, so
  an agent's text has to give the reason for the change instead.
  `.vale/DispatchR/ProjectOwner.yml` refuses "the owner" in the title and the
  description of a pull request. `.vale/DispatchR/OwnerDecided.yml` refuses "the
  owner decided", "the owner said", and "the owner asked" in a commit message.
  Both rules allow the owner of something else, such as "the car's owner".
- Pull requests: `python3 scripts/open-pull-request.py` opens a pull request or
  replaces its description. If an agent's title or description fails the wording
  check, the script changes nothing on GitHub. If the base branch has newer wording
  rules or a newer version of Vale than your branch, the script does not open a
  pull request. In that case, it also does not replace a description for an
  agent. The script refuses to open a pull request for a branch that has a
  conflict with its base branch. If your branch has a conflict with another open
  pull request, the script opens your pull request and lists the files that have
  a conflict. To make only the checks, add `--dry-run`.
- Accessible documents: [markdownlint](https://github.com/DavidAnson/markdownlint)
  refuses a skipped heading level, a second top heading, bold text used as a
  heading, an image with no alt text, and link text such as "click here".
  `pre-commit run markdownlint-cli2 --all-files` runs it on its own.
- Paths: `python3 scripts/check-doc-paths.py` reads the paths named in
  `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `CODE_QUALITY.md`,
  `docs/process/llm-agents.md`, this file, the workflows, and the files in
  `.agents/agents/` and `.claude/agents/`. If git does not track one of those
  paths, the script fails. Each file in `.claude/agents/` must name the file in
  `.agents/agents/` that has the same file name. If a citation names a Markdown
  file and a heading that the file does not have, the script fails too. The
  script also fails if a citation such as "0004, section 12" names a section
  that is not in the cited document.
- Roadmap: if the roadmap has no link to one of the accepted decision records,
  `python3 scripts/check-roadmap.py` fails. The script also fails if the roadmap
  leaves out any requirement in `docs/requirements/inventory.md`, or if an
  expected date is not a month, a range of months, or one of the other words
  that the roadmap explains. The workflow `.github/workflows/update-roadmap.yml`
  updates the dates. Whoever starts the workflow gives it the dates. It opens a
  pull request that merges without an approval once the checks pass. On that
  pull request, the script fails if anything changed except the dates and the
  day of the update. It also fails if a goal changed. The workflow signs in with
  the same [GitHub app](https://docs.github.com/apps) as
  `.github/workflows/back-out-red-change.yml`. To set the dates by hand, or to
  change a status, edit the page in a pull request of your own.
- Temporary wording: `pre-commit run check-temporary-wording --all-files` finds
  phrases such as "until ... is built". They are often in sentences that stop
  being true once a missing part of Dispatch-R is built. If a sentence with such
  a phrase is not in `scripts/temporary-wording.toml`, the check fails. The check
  misses a sentence that uses other words. For each sentence, that file names the
  part of Dispatch-R that will make the sentence false. After the part is built,
  the check fails until someone rewrites or removes the sentence. The comment at
  the top of the file explains how to add a sentence.
- Passages that a change makes false: `python3 scripts/find-related-passages.py`
  lists the paragraphs in our documents that share the most words with the
  paragraphs you changed. Read the list, and look for a paragraph that your
  change makes false. The list can miss a paragraph that uses different words for
  the same thing, so search for those words too. The automatic checks do not run
  this script.
- Source lint: `npm ci --prefix tools/screen-check/lint` once. The screen check then runs [html-validate](https://html-validate.org/) and [stylelint](https://stylelint.io/) on a page file before it starts any browser (`--checks html-validate,stylelint` runs only those, in seconds). A GitHub job also runs stylelint on every style sheet in `crates/`. To run that lint yourself, run `npx --prefix tools/screen-check/lint stylelint --config tools/screen-check/lint/stylelint.config.mjs "crates/**/*.css"`.
- The screen check's other outside tools come with the same `npm ci`: [Lighthouse](https://github.com/GoogleChrome/lighthouse), [Siteimprove Alfa](https://github.com/Siteimprove/alfa), [odiff](https://github.com/dmtrKovalenko/odiff), [reg-cli](https://github.com/reg-viz/reg-cli), and [pseudo-localization](https://github.com/tryggvigy/pseudo-localization) (Node 22.22.2 or a later 22, 24.15 or later, or 26 and up). Alfa runs the `node` that it finds on your `PATH`.
- Change size: if you staged changes to more than 400 lines of the program,
  `python3 scripts/check-change-size.py` fails. To see which files count, read
  CONTRIBUTING.md. `python3 scripts/check-change-size.py origin/main` measures a branch the way
  its pull request is measured. For a stacked one, name the branch below it
  instead. Only the owner can let a bigger change through. To do that,
  commit it with `check-change-size` added to `SKIP` (for example
  `SKIP=check-change-size git commit`), then give its pull request the "large
  change" label. If an LLM agent pushes, a hook measures every commit on the
  pushed branch that is not on the main branch yet. A branch can go past the
  limit even if each of its commits is under the limit. If the branch builds on
  the branch of another pull request, run `CHANGE_BASE=origin/BRANCH git push`.
  The hook then measures only the commits on top of that branch. The hook does
  not measure a branch whose name starts with `mvp/`. Such a branch
  holds an early demonstration of a feature, and its code reaches the main
  branch in pull requests that are under the limit. If the owner approved a
  large change, save the owner's words in a file inside the .git folder. The hook
  prints the path of the file, which holds the hash of the first commit on your
  branch and the name of the branch. When you push again, the hook prints the
  owner's words and lets the push through. A branch with another name needs a new
  approval, even if it builds on the approved branch. If you use the name again for
  a new branch that starts from main, you also need a new approval. The pull request
  still needs the "large change" label.
- MVP branches: `sh scripts/check-mvp.sh` runs the smallest set of tests, which
  has to pass on every branch whose name starts with `mvp/`. After each push to
  such a branch, the workflow `.github/workflows/mvp.yml` runs this script, the
  search for secrets, and the commit hooks. If someone pushed without the hooks,
  this run finds most of what the hooks would have refused. This run does not
  check commit messages or changes to protected files. It also cannot look for
  the words on a private word list, because GitHub does not have the list. On an
  MVP branch, `scripts/run-unless-mvp.sh` skips the checks of wording, comments,
  and size. A push to an MVP branch also skips the mutation tests and the check
  against the newest main branch. `scripts/run-checks.sh` runs every check even
  on an MVP branch.
- Risk of a change: `python3 scripts/describe-risk.py origin/main` prints a risk
  level and lists what your branch edits, such as protected files, checks, and
  requirements. When you open or update a pull request, the workflow
  `.github/workflows/risk.yml` puts the same text at the top of the description.
  If the pull request comes from a fork, the text is only on the summary page of
  the workflow's run.
- Large and stray files: the commit hooks refuse a file over 100 KB (the few
  allowed ones are listed in `.pre-commit-config.yaml`).
  `sh scripts/check-ignored-files.sh` refuses a file that `.gitignore` lists,
  such as a private note (`*.local.md`), a plan, or a backup copy.
- Protected files: `sh scripts/check-protected-files.sh` lists the staged files
  that are in [protected-files.txt](protected-files.txt). A hook refuses an LLM
  agent's commit that touches one of them. Git does not run this hook during a
  rebase. If a merge, a cherry-pick, or a revert has no conflicts, git does not
  run the hook either. On a pull request, each protected file that changed gets a
  note. The pull request can still be merged.
- Old backups: after every commit by an LLM agent, a hook removes backups older
  than 14 days. If a tracked file has an uncommitted change, the hook removes
  nothing. If a commit made before a backup is not on a remote yet, the hook
  keeps that backup. `sh scripts/clean-backups.sh` lists what it would remove. A
  backup may hold a copy of a file that git never tracks. The hook removes that
  copy with the rest of the backup. If you need the copy for more than 14 days,
  rely on the backups that your computer makes. If you add a file to an old
  backup folder, the 14 days start again for that folder. A file left loose in
  the backups folder is never removed.
- Secrets: `gitleaks git --redact --no-banner .` (install [gitleaks](https://github.com/gitleaks/gitleaks))
  looks for passwords, tokens, and keys, in the history too.
- Dependencies and features: `cargo machete` ([cargo-machete](https://github.com/bnjbvr/cargo-machete))
  finds unused dependencies. `cargo hack --each-feature check --workspace`
  ([cargo-hack](https://github.com/taiki-e/cargo-hack)) builds each feature on its own, so a
  module can be switched off.
- Translations: `pre-commit run check-translations --all-files` checks
  that every language has every message. The same command checks that the
  American English files have each message the code uses. It uses Mozilla's
  [compare-locales](https://github.com/mozilla/compare-locales). `l10n.toml`
  lists the languages.
- Words, TOML, and links: `pre-commit run typos --all-files` runs
  [typos](https://github.com/crate-ci/typos) at the version that the commit
  hooks pin. It checks for American English spelling. `_typos.toml` lists
  names and terms that the project uses, and typos accepts them.
  `taplo fmt --check` ([Taplo](https://taplo.tamasfe.dev/))
  checks TOML formatting. `git ls-files -z -- '*.md' | xargs -0 lychee --offline --no-progress`
  ([lychee](https://lychee.cli.rs/)) checks links
  to files in the repository. The nightly run also follows links to other sites
  with `python3 scripts/check-outside-links.py lychee unanswered-links.json`. If
  a page is gone, the script reports the link that night. If a site does not
  answer, the script reports the link after 14 days with no answer. No program
  can follow a link to a site that refuses automated visitors.
- Tests: `cargo nextest run --workspace` ([cargo-nextest](https://nexte.st)) runs the
  tests. Run the doctests with `cargo test --doc --workspace`, because nextest skips them.
- The merge queue: if a check fails in GitHub's merge queue, GitHub takes the pull
  request out of the queue. The workflow `.github/workflows/left-the-queue.yml` then
  writes the reason in a comment on the pull request.
- A failed check: if a check fails on a pull request, the workflow
  `.github/workflows/draft-failing-pull-requests.yml` turns the pull request into a
  draft and writes a comment that names the check. A check that fails only because the
  label "large change" or "slower is fine" is missing does not count as a failure.
  After a repair, the workflow marks the pull request as ready again. If a person made
  the draft, the workflow never marks it as ready. If you want to keep a draft that the
  workflow made, write a comment with the words "keep draft" on the pull request.
  GitHub turns off auto-merge on a draft, so turn it on again yourself. To see what the
  workflow would do, run
  `python3 scripts/draft-failing-pull-requests.py COMMIT --dry-run` with the full hash
  of the newest commit of the pull request.
- A change that breaks main: if `.github/workflows/ci.yml` fails on the main branch,
  the workflow `.github/workflows/back-out-red-change.yml` looks for the pull request
  that broke it. It first runs the failed jobs again. If they pass, it adds them to
  the issue "Checks that failed at random". If they fail again, it runs the checks on
  the last known good commit, and on each later pull request alone. If it finds that
  one pull request is the cause, it opens a new pull request that undoes that whole
  pull request. If the new pull request is an exact revert, the workflow puts it in
  the merge queue without the owner's approval. If the workflow cannot take the cause
  out, it writes a comment that asks someone to repair main.
  `python3 scripts/back-out-red-change.py --dry-run` prints the next step and changes nothing.
  The comment at the top of the script gives the rules. The workflow signs in as a
  [GitHub App](https://docs.github.com/en/apps). The app is installed on this
  repository, and it may write to `Actions`, `Contents`, `Merge queues`, and
  `Pull requests`. The rules of the main branch have to let a pull request merge without
  an approval, and the app must not be able to bypass them. The environment `back-out`
  holds the variable `BACK_OUT_APP_ID` with the client ID of the app, and the secret
  `BACK_OUT_APP_KEY` with its private key. Only the main branch may use that
  environment. Otherwise, everyone who can push a branch could read the key.
- Checks that fail at random, nightly only: the job `random-failures` in
  `.github/workflows/ci.yml` looks for checks that failed and later passed although no
  file changed. It reads every run of the last week, such as a run on a pull request, in
  the merge queue, or on the main branch. It adds each check that it finds to the issue
  "Checks that failed at random". To see what it would add, run
  `python3 scripts/list-random-failures.py --dry-run`.
- Workflow files: `zizmor --offline .github/workflows` ([zizmor](https://docs.zizmor.sh/)) and
  `actionlint` ([actionlint](https://github.com/rhysd/actionlint)) check them for
  mistakes and security weaknesses. Every action is pinned by commit.
- Base images: the commit hooks fail if a `Dockerfile` names a base image by a
  tag and gives no digest.
- The web page: the automatic checks build the page and run the screen check on
  it. The [screen check's README](../../tools/screen-check/README.md) lists the
  commands. [wasm-tools](https://github.com/bytecodealliance/wasm-tools) refuses
  WebAssembly features that some browsers do not have yet. The checks also
  measure the page after compressing it with gzip. If the compressed page is
  over 1 MB, the checks fail. To check the WebAssembly features and the page size
  yourself, copy the commands from the `web-page-build` job in
  `.github/workflows/ci.yml`.
- The container image: the automatic checks build the image from the
  `Dockerfile` twice. One build runs on an x86_64 computer, and the other build
  runs on an arm64 computer. Then `scripts/check-container.sh` starts the image with a
  published port. The script reads the `--publish` option from
  `docs/install.md`. The script makes a pretend device on the internet. If that
  device gets the web page, the script fails. The script runs on
  [Linux](https://kernel.org/) and needs administrator rights:
  `sudo sh scripts/check-container.sh docker dispatchrr`.
- The screen check's tests: `python -m unittest discover tools/screen-check/tests` (needs a browser).
  First install `tools/screen-check/testers-requirements.txt`. If the package
  `mcp` from that file is missing, Python skips the tests of
  `tools/screen-check/try_jobs.py`.
  To pick the browser that the tests open, set `SCREEN_CHECK_BROWSER` to
  `chromium`, `firefox`, or `webkit`. Without a setting, the tests open
  `chromium`. The automatic checks run the tests in all three.
  The automatic checks run these tests on the pull request and on the main branch
  if a change touches one of these files:
  - a file in `tools/screen-check` other than its `README.md`
  - `crates/dispatchrr-web-shell/src/frame.css`
  - a file in `crates/jmri-records/tests/layouts/mega.jmri`
  - `docs/ROADMAP.md` or `docs/design/ux-foundation.md`
  - `.agents/agents/phone-tester.md` or `.claude/agents/phone-tester.md`
  - `.github/workflows/screen-check-tests.yml`
  - `scripts/check-opened-files.py`

  The tests of the screen checker also run every night.
  The commit hooks run two of the test files too, because those two need no
  browser. `tools/screen-check/tests/test_readme.py` compares the table in the
  README with the checks in the code.
  `tools/screen-check/tests/test_workflow.py` reads
  `.github/workflows/screen-check-tests.yml`.
- A pull request that changes the code that writes layout folders has real
  [JMRI](https://www.jmri.org/) load and save an edited copy of the sample
  layout. JMRI also does this if a pull request changes the version of Rust or of
  a crate. See `tools/layout-roundtrip/README.md`, "Check a layout that
  Dispatch-R edited". This check also runs every night. The workflow is
  `.github/workflows/layout-round-trip.yml`.
- The check scripts' own tests, each on a throwaway repository: every
  `scripts/tests/test-*.sh` (`sh scripts/tests/run-shell-tests.sh` runs them all,
  and `scripts/tests/test-mutation-settings.sh` needs cargo-mutants and
  cargo-nextest), the slow test of `scripts/run-checks.sh`
  (`sh scripts/tests/run-shell-tests.sh scripts/tests/slow`), plus
  `python3 scripts/tests/test-check-private-terms.py`,
  `python3 scripts/tests/test-check-personal-details.py`,
  `python3 scripts/tests/test-check-comment-density.py`
  (needs rustloc), `python3 scripts/tests/test-check-comment-wrap.py`,
  `python3 scripts/tests/test-check-copied-text.py`,
  `python3 scripts/tests/test-check-opened-files.py`,
  `python3 scripts/tests/test-check-outside-links.py`,
  `python3 scripts/tests/test-check-page-in-firefox.py`,
  `python3 scripts/tests/test-check-roadmap.py`,
  `python3 scripts/tests/test-check-tools.py`,
  `python3 scripts/tests/test-draft-failing-pull-requests.py`,
  `python3 scripts/tests/test-find-related-passages.py`,
  `python3 scripts/tests/test-list-random-failures.py`,
  `python3 scripts/tests/test-name-models.py`,
  `python3 scripts/tests/test-open-pull-request.py`,
  `python3 scripts/tests/test-update-names.py`,
  `python3 scripts/tests/test-update-roadmap.py`,
  `python3 scripts/tests/test-vale-in-tests.py` (needs Vale),
  `python3 scripts/tests/test-check-commit-wording.py` (needs Vale),
  `python3 scripts/tests/test-check-agent-wording.py` (needs Vale),
  `pre-commit run blank-lines-tests --all-files`,
  `pre-commit run check-open-pull-requests-tests --all-files`,
  `pre-commit run compare-without-comments-tests --all-files`,
  `pre-commit run pick-checks-tests --all-files --hook-stage manual`,
  `pre-commit run repeated-names-tests --all-files`,
  `pre-commit run temporary-wording-tests --all-files`,
  `pre-commit run changed-assertions-tests --all-files`,
  `pre-commit run describe-risk-tests --all-files`,
  `python3 scripts/tests/test-risk-wording.py` (needs Vale),
  `pre-commit run untested-lines-tests --all-files`,
  `python3 scripts/tests/test-check-change-size.py`,
  `python3 scripts/tests/test-check-review-quotes.py`,
  `python3 scripts/tests/test-find-shipping-files.py`,
  `pre-commit run wording-rule-tests-tests --all-files`,
  `python3 scripts/tests/test-run-speed-checks.py`,
  `python3 tools/layout-roundtrip/tests/test_roundtrip.py`,
  `python3 tools/layout-roundtrip/tests/test_check_edited.py`,
  `sh agent-workflow/plugin/tests/run.sh` (needs Python 3.11, and does not run
  on Windows),
  `pre-commit run ast-grep-tests --all-files`,
  `pre-commit run ast-grep-path-tests --all-files`,
  `python3 scripts/tests/test-review-gate.py`,
  `python3 scripts/tests/test-skips-in-documents.py`,
  and `python3 scripts/tests/test-review-gate-callers.py`, which fails if any
  known caller of the review gate (`.claude/settings.json`,
  `.pre-commit-config.yaml`, and `scripts/tests/review-gate-callers.txt`) uses
  an option the gate no longer has.
- Editors: `.editorconfig` sets encoding, line ends, and indentation.
- Plain files. The commit checks refuse a JSON or YAML file that does not parse.
  They refuse a file with a merge mark. They also refuse a missing final newline
  and trailing spaces, and they repair those two in your file. Stage the repaired
  file, and commit again. Some test data, license files, and one file that ESLint
  writes are left alone. The comments in `.pre-commit-config.yaml` name them.
  Trailing spaces stay in Markdown.
- Before a commit: pre-commit runs the fast checks on what is staged
  (`.pre-commit-config.yaml`). `pre-commit run --all-files` runs the fast checks
  on everything, and `pre-commit install` makes git run them for you, before
  each commit, before each push, on each commit message, and after each commit.
  Add `-f` to replace hooks installed some other way, and run it again when the
  types of hook in `default_install_hook_types` change. In an LLM agent's clone,
  `scripts/run-checks.sh` stops at once if one of these hooks is missing. To look
  for the hooks yourself, run `sh scripts/check-git-hooks.sh`.
- Review gate, for LLM agents: after you run `pre-commit install`, Claude Code
  cannot commit a change until a reviewer has passed it. The review covers every
  change made since the last commit. The steps of a review are in
  `docs/process/review.md`. The gate also refuses to push a new commit until a
  reviewer has passed it. You can make a commit without a review on a branch whose
  name starts with `mvp/`. Before you push that commit to any other branch, it
  needs a review. The gate does not check a push to a new branch if GitHub already
  has every commit in the push. For this reason, `scripts/open-pull-request.py`
  opens no pull request for a branch that has a commit from an MVP branch. Commits
  made by merge, cherry-pick, or rebase skip the commit check, so the push check
  catches them. The commit check
  measures from HEAD, so to change the last commit use
  `git reset --soft HEAD~1` and commit again, not `git commit --amend`.
  The hooks go through `scripts/run-review-gate.sh`, which runs the gate as
  last committed, not the working copy. A reviewer subagent's closing verdict
  line is recorded by a Claude Code hook (`.claude/settings.json`). A
  [project's cloud thread](https://code.claude.com/docs/en/claude-projects) runs
  none of this repository's Claude Code hooks, so the reviewer files the line
  there with `sh scripts/run-review-gate.sh file-verdict "LINE"`. Only the
  reviewer runs that command, never the agent whose work is reviewed. The gate
  checks only commits and pushes made with `CLAUDE_CODE_CHILD_SESSION=1`,
  which Claude Code (v2.1.172 and later) sets for the commands its tools
  run, so a person's commits and pushes are not checked. If the gate cannot run, the
  Claude Code hook refuses only commands that mention a commit or a push. After any change
  to the gate or its hooks, try the installed guard before finishing: an
  ordinary command must go through and an unreviewed commit must be refused.
  A change sent in from outside is reviewed
  as a pull request instead, by the owner (`CONTRIBUTING.md`, "Steps for every
  change", step 4). Branch protection,
  [Gerrit](https://www.gerritcodereview.com/)'s review labels, and
  [git-appraise](https://github.com/google/git-appraise) all record reviews on a
  server or in git notes, after a change is committed. None of them can stop an
  agent from committing an unreviewed tree on its own machine, which is the one
  thing the gate is for.
- Speed: `cargo bench -p jmri-records --bench mega` reads and edits
  the files of a railroad as large as Miniatur Wunderland. If a step takes much
  more work than before, the command fails.
  `cargo bench -p alias-search --bench search` fails when making or searching a
  list of 18,000 entries takes much more work than before.
  `cargo bench -p dispatchrr-inventory --bench item_search` reads and prepares a
  list of 13,000 cars and 5,000 locomotives and then searches it. If one step
  takes much more work than before, the command fails.
  `cargo bench -p dispatchrr-equipment --bench locomotive_link` fails when
  linking 5,000 locomotives to their DCC records takes much more work than before.
  `python3 scripts/run-speed-checks.py origin/main` runs all four
  benchmarks. A benchmark then also fails if it needs over 3% more
  instructions than on the main branch. If a pull request can change the speed of
  a benchmark, the automatic checks run that comparison. If the owner thinks a
  change is worth the extra instructions, the owner allows the label "slower is
  fine" for that pull request. The owner or an LLM agent then adds the label.
  [Gungraun](https://github.com/gungraun/gungraun) counts processor instructions,
  so a slow or busy computer gives the same result. You need
  [Valgrind](https://valgrind.org/), which has no Windows version, and
  `cargo install gungraun-runner --locked --version <the version in Cargo.lock>`. If a
  change is worth the extra work, raise the fixed limit in the same change. The
  label turns off only the 3% comparison. The fixed limits are in
  `crates/jmri-records/benches/mega.rs`,
  `crates/alias-search/benches/search.rs`,
  `crates/dispatchrr-inventory/benches/item_search.rs`, and
  `crates/dispatchrr-equipment/benches/locomotive_link.rs`.
- `cargo test -p jmri-records --test other_layouts` reads railroads that
  other modelers published. The test for a railroad you have not downloaded is
  shown as ignored. See
  [other-layouts/README.md](../../other-layouts/README.md) for how to download them.
  The nightly run downloads them all, and fails if one is missing.
- The newest main branch: `python3 scripts/check-with-main.py compile` joins
  your change with the newest main branch in a separate folder. Your own files
  stay as they are. If git finds a conflict, the command fails. If your change
  and main both have new code, the command compiles the two together. If an LLM
  agent pushes, a hook does the same for the pushed commit.
- Other open pull requests: a pull request can add or tighten a check that another
  open pull request breaks, although each of them passes the checks by itself.
  `python3 scripts/check-open-pull-requests.py` names the open pull requests that
  would fail after your last commit merges. If an LLM agent pushes, a hook runs the
  script and never refuses the push. If neither your change nor an open pull
  request edits a check, the script ends after about one second. Otherwise, it needs
  about 20 seconds for each pull request, and it works on four at once. It runs only
  the quick checks. The script runs the checks of the other pull requests on your
  computer, before anyone may have reviewed them. For safety, it skips pull requests
  that come from a fork or that a program opened. The script needs
  [PyYAML](https://pyyaml.org/).
- Rust lines with no test: `python3 scripts/check-with-main.py mutants` runs
  [cargo-mutants](https://mutants.rs/) on the lines that you changed. The command
  also needs [cargo-nextest](https://nexte.st), which runs the tests but not the
  doctests. cargo-mutants breaks one of those lines at a time. If every test still
  passes after one of those edits, the command fails. If an LLM agent pushes Rust
  code that has not passed these tests, a hook refuses the push. The tests can
  take more than ten minutes, because the tool runs the tests of the changed
  crate again for each edit.
- Python lines with no test:
  `pre-commit run check-untested-lines --all-files --hook-stage manual` breaks
  the changed lines of a Python script one by one. After each edit, it runs the
  script's tests. If every test still passes, the command reports the line.
  `sh scripts/run-checks.sh` runs this check with the slowest tests. The check uses
  [poodle](https://github.com/WiredNerd/poodle). Poodle needs Python 3.11 or
  newer. The check can take several minutes, because it runs the tests again for
  each edit. The check does not run on Windows. The check skips
  `tools/screen-check`. The top of `scripts/check-untested-lines.py` lists the
  code that the check does not break. It also explains how to leave out a line
  that no test can check.
- Complicated code: first run
  `cargo llvm-cov --workspace --locked --lcov --output-path lcov.info` (needs
  [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)). Then run
  `cargo crap --workspace --lcov lcov.info --fail-above --threshold 30` (needs
  [cargo-crap](https://github.com/minikin/cargo-crap)). If a function is
  complicated and poorly tested, the second command fails. If a pull
  request changes the code or the tests of a crate, both commands run. They also run
  after a merge on the main branch.
- Security advisories: `cargo deny check advisories` looks for newly published
  security advisories. If the check finds one at night, the nightly run fails. If
  the check finds one on a pull request, the run still passes.
- Nightly only: `cargo mutants --workspace` (needs
  [cargo-mutants](https://mutants.rs) and [cargo-nextest](https://nexte.st))
  changes the code to see whether a test fails. If one of the mutation jobs takes
  70 minutes or longer, it fails with a message about how to add another job.
  `sh scripts/save-sample-railroad.sh <JMRI folder>`, followed by the tests,
  shows whether the newest [JMRI](https://www.jmri.org/) still saves files that
  Dispatch-R can read.
  `sh scripts/check-mirror.sh <mirror address>` fails when a commit has been
  on the main branch for more than a day and the project's mirror still does not
  have it.
- New random input, nightly only: the job `new-random-input` gives new input to the
  tests that make random input. Those tests get the same input in all other runs.
  If the job fails, it prints a number. To repeat the failure on your computer, run
  `PROPTEST_RNG_SEED=<the number> cargo test --workspace`. Before you repair the
  fault, add a test with the input that failed. For the tests with damaged files,
  you can commit the seed that proptest saved instead (see
  `crates/dispatchrr-server/tests/damaged_files/main.rs`). The input is then
  tested on every pull request.
- Advisory only: if a commit in a pull request has an `Assisted-by:` line, the
  automatic checks also run the [aislop](https://github.com/scanaislop/aislop)
  detector. The detector reads only the files that the pull request changes. The
  job summary lists what the detector finds. The detector never fails a run.
  `.aislop/config.yml` switches off the rules whose reports are false, and gives
  the reasons.
- On a pull request, the automatic checks add a note listing test assertions
  that were changed or removed next to a code change. The note also lists each
  new skipped test. The review brief has these two lists too.

The checks that run on every change finish in about 5 minutes. A check that has
caught nothing in about 50 changes is reviewed and dropped unless it guards
safety. LLM agents note each catch in their pull requests, so that catches can
be counted. If an established, maintained checker already does a job
([axe](https://github.com/dequelabs/axe-core) for accessibility, and clippy and
ruff for code), use it rather than writing our own. Our own checks cover only
what is particular to this project.

Each crate also has to build with the Rust that the `rust-version` line in its
`Cargo.toml` names.
[cargo-hack](https://github.com/taiki-e/cargo-hack) reads the `rust-version` of
each crate and installs that version of Rust with
[rustup](https://rustup.rs/). Then it builds and tests the crate with that
version:

```sh
cargo install --locked cargo-hack
cargo hack --rust-version build --workspace --all-targets --locked
cargo hack --rust-version test --workspace --locked
cargo hack --rust-version check --workspace --all-targets --target x86_64-pc-windows-gnu --locked
cargo hack --rust-version check -p dispatchrr-web -p dispatchrr-equipment -p dispatchrr-inventory --target wasm32-unknown-unknown --locked
```

The last two commands are for the dependencies that are compiled only for
Windows or for the browser. The first two commands skip those dependencies on
[Linux](https://kernel.org/). The Windows command also needs a C compiler for
Windows, because [SQLite](https://sqlite.org/) is written in C. If you use
[Ubuntu](https://ubuntu.com/), install the package `gcc-mingw-w64-x86-64`.

Set a crate's `rust-version` to the oldest Rust that all the crate's
dependencies support. Count the dependencies of the crate's tests and benchmarks
too. No crate can go below 1.85, because the workspace uses the 2024 edition of
Rust.

If a change makes a crate need a newer Rust, raise that crate's `rust-version`
in the same change. Also raise `rust-version` in every crate that depends on
that crate. Say why in the commit message. A fix for a security problem is
always a good enough reason.

If the newest release of a dependency is too new for a crate's `rust-version`,
`cargo update` and [Dependabot](https://github.com/dependabot) still pick that
release. The setting in `.cargo/config.toml` makes them do that. If a crate's
`rust-version` is then too low, the commands above fail. Raise `rust-version` in
the change that updates the dependency.

The commands above fail if a `rust-version` is too low. To find a `rust-version`
that is too high, run these commands:

```sh
cargo install --locked cargo-msrv
python3 scripts/check-rust-versions-needed.py
```

The script copies the workspace and lowers every `rust-version` in the copy.
Then [cargo-msrv](https://github.com/foresterre/cargo-msrv) searches for the
lowest version of Rust that builds each crate. cargo-msrv downloads a list of all
versions of Rust. If the server with that list does not answer or refuses the
download, the script waits and tries again, up to three times. The script also
needs the C compiler for Windows. GitHub runs this script in the job
`rust-version-not-too-high`. To test the script itself, run
`python3 scripts/tests/test-check-rust-versions-needed.py`.

The automatic checks do not run any tests on Windows for now. A change that
fails a test on Windows passes them. They still refuse code that does not
compile for Windows. The job `windows` in `.github/workflows/ci.yml` is off.
The comment above the job explains when to turn the job on again. Windows reads
paths and links in its own way. When the job is on, it runs the tests of the
crates that open files. To run the same tests on a computer with Windows, turn
on Developer Mode in the Windows settings and run this command in PowerShell or
Git Bash. Without Developer Mode, Windows does not let an ordinary user make
the symbolic links that some tests need. In WSL, the tests run on Linux.

```sh
cargo test --locked --no-fail-fast -p dispatchrr-server-shell -p dispatchrr-server -p dispatchrr-jmri-storage -p jmri-records -p dispatchrr-layout-save -p dispatchrr-layout-data
```

One more test opens a network share on the same computer. Only an administrator
can open that share. Open the terminal with "Run as administrator", then run
this command:

```sh
cargo test --locked -p dispatchrr-server --test program -- --ignored
```

(`cargo fmt --all`, without `--check`, fixes the formatting for you. The
`cargo deny` check needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), which
`cargo install --locked cargo-deny` installs. The commands are written for a POSIX
shell, and Windows users can run them in Git Bash or WSL.)
