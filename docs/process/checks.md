# Checks

This page lists Dispatch-R's checks and the commands that run them on your own
machine. Some checks run on every change, and some run every night. People start
the rest by hand. Most of the rules that the checks enforce are in
[CONTRIBUTING.md](../../CONTRIBUTING.md) and [CODE_QUALITY.md](../../CODE_QUALITY.md).
The rest are stated below.

[GitHub](https://github.com/) runs these commands on every pull request. The run
on GitHub also fails if the compiler gives any warning while it builds the code
or the tests. You can run any of the commands earlier on your own machine, but
you do not have to. If you keep a private word list, do run
`python3 scripts/check-private-terms.py` yourself, because GitHub does not have
the list.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p dispatchrr-web -p dispatchrr-equipment -p dispatchrr-inventory --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
sh scripts/check-comments.sh
python3 scripts/check-change-size.py origin/main
sh scripts/check-plain-text.sh
python3 scripts/check-private-terms.py
sh scripts/check-crate-lints.sh
python3 scripts/check-comment-density.py
python3 scripts/check-comment-wrap.py
cargo deny check bans sources licenses
pre-commit run --all-files
```

If you change a screen, also run the
[screen check](../../tools/screen-check/README.md). It needs
[Python](https://www.python.org/) and the browsers that the README names.

The automatic checks also keep the code easy to read. Each of these can be run
on its own from the repository root:

- [Rust](https://www.rust-lang.org/): `cargo clippy --workspace --all-targets` also warns about functions
  that are too long, too tangled, or nested too deeply (limits in `clippy.toml`),
  about names that would fit any variable, such as `tmp`, about errors that are dropped, about
  a `sleep`, and about leftover `dbg!` and `println!` in library code.
- Python, everywhere in the repository: `pip install -r tools/requirements-dev.txt`,
  then [ruff](https://docs.astral.sh/ruff/)'s `pre-commit run ruff-check --all-files` and
  `pre-commit run ruff-format --all-files` (limits and rules in `ruff.toml`,
  including early-exit style, print, and security rules) and
  `vulture tools/ scripts/ --min-confidence 80 --exclude node_modules` (unused code,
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
- [Node](https://nodejs.org/) package licenses: `(cd tools/screen-check/lint && npx --no-install licensee --errors-only)`
  ([licensee](https://github.com/jslicense/licensee.js)) checks them against
  `tools/screen-check/lint/.licensee.json`.
- Private words: `python3 scripts/check-private-terms.py` refuses any
  file or file name that has a word from a private list of names, places, and
  addresses. The list is one word per line, below a line holding only `---`, in
  `docs/process/private-terms.local.md` or the file named by
  `DISPATCH_R_PRIVATE_TERMS`. The automatic checks do not have the list, so run
  this one yourself. `sh scripts/check-plain-text.sh` needs no list. It catches
  common slips, such as a link to a chat with an LLM. The commit hooks run
  both on the commit message too. The review looks for what both miss.
- Commit messages: the summary must open with a word such as "Add" or "Fix". The
  summary must end without a period. The reason for the change goes below a blank
  line. To check a message, save the message in a file. Then run
  `python3 scripts/check-commit-form.py FILE` for the form and
  `sh scripts/check-commit-wording.sh FILE` for the wording. Install
  [Vale](https://vale.sh/) yourself and run `pre-commit run vale-sync` before the
  first wording check. The copy of Vale that the commit hooks install works only
  inside the hooks. In an LLM agent's clone, the hooks run both commands on
  every message. The agent switches them on with `git config dispatchr.agent true`.
  The hooks also refuse an agent's message that does not end with a line such as
  `Assisted-by: LLM`.
- Personal details: `python3 scripts/check-personal-details.py` refuses an e-mail
  address, an IPv4 address, a home folder, and a web address or login on a home
  network. Addresses reserved for examples pass, and so does `/home/someone`.
- Notes that text was replaced: [Vale](https://vale.sh/) refuses the usual wording of such notes
  (`.vale/DispatchR/HistoryNote.yml`).
- Links to other projects: Vale refuses the first mention of another project if
  the mention has no link. The rule reads documents. It also reads the comments
  in Rust, Python, JavaScript, shell, YAML, and TOML files. It reads the comments
  in Dockerfiles and `.dockerignore` files too. The list of names is in
  `.vale/DispatchR/UnlinkedProject.yml`.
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
  `python3 scripts/check-comment-wrap.py` fails a Rust comment line that runs
  past column 80 or is broken early. Code blocks, tables, link definitions, and
  indented lines, other than a list item's, are kept as written.
- Old behavior: ast-grep refuses the `#[deprecated]` attribute in Rust code. It also
  refuses a function, type, or variable whose name contains `legacy`. Code
  that reads an old file format is named for the format. Vale refuses comments
  and documents about older versions of our own code
  (`.vale/DispatchR/OldBehavior.yml`).
- Spacing: `pre-commit run check-blank-lines --all-files` fails a multi-line
  `if`, `match`, or loop with no blank line before or after it.
- Repeated names: `pre-commit run check-repeated-names --all-files` fails if two
  types share too many field or variant names. The comment at the top of
  `scripts/check-repeated-names.py` gives the limits. If the types have to be
  separate, add an entry to `scripts/separate-types.toml` and give the reason in
  the entry.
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
  `python3 scripts/check-copied-text.py <clone of JMRI>` runs every night. The
  script fails if one of our files has ten or more words in a row that are also in
  JMRI's code, sample scripts, help pages, or screen text.
- Crate settings: `sh scripts/check-crate-lints.sh` checks the settings of each
  crate. Every crate has to take each setting under `[workspace.package]` in
  `Cargo.toml` from the workspace. Every crate also has to set its own
  `rust-version`.
- Crate direction: `python3 scripts/check-architecture.py` fails if a
  stand-alone crate depends on a `dispatchrr-` crate.
- Wording: Vale checks text against our rules in `.vale/DispatchR` and against
  the published rules that `.vale.ini` turns on. It reads Markdown files. In Rust,
  Python, JavaScript, and shell files, it reads the comments and the strings. In
  YAML files, TOML files, Dockerfiles, and `.dockerignore` files, it reads the
  comments. In our Rust, Python, and shell
  tests, it skips the strings that are test data. Every rule reads every type of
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
- Accessible documents: [markdownlint](https://github.com/DavidAnson/markdownlint)
  refuses a skipped heading level, a second top heading, bold text used as a
  heading, an image with no alt text, and link text such as "click here".
  `pre-commit run markdownlint-cli2 --all-files` runs it on its own.
- Paths: `python3 scripts/check-doc-paths.py` fails if a path named in
  `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `CODE_QUALITY.md`, this file, or a workflow is not tracked by git,
  or if a heading named beside a Markdown file's name does not exist. The script also
  fails if a citation such as "0004, section 12" names a section that is not in
  the cited document.
- Roadmap: if the roadmap has no link to one of the accepted decision records,
  `python3 scripts/check-roadmap.py` fails. The script also fails if the roadmap
  leaves out any requirement in `docs/requirements/inventory.md`.
- Source lint: `npm ci --prefix tools/screen-check/lint` once. The screen check then runs [html-validate](https://html-validate.org/) and [stylelint](https://stylelint.io/) on a page file before it starts any browser (`--checks html-validate,stylelint` runs only those, in seconds). A GitHub job also runs stylelint on every style sheet in `crates/`. To run that lint yourself, run `npx --prefix tools/screen-check/lint stylelint --config tools/screen-check/lint/stylelint.config.mjs "crates/**/*.css"`.
- The screen check's other outside tools come with the same `npm ci`: [Lighthouse](https://github.com/GoogleChrome/lighthouse), [Siteimprove Alfa](https://github.com/Siteimprove/alfa), [odiff](https://github.com/dmtrKovalenko/odiff), [reg-cli](https://github.com/reg-viz/reg-cli), and [pseudo-localization](https://github.com/tryggvigy/pseudo-localization) (Node 22.22.2 or a later 22, 24.15 or later, or 26 and up). Alfa runs the `node` that it finds on your `PATH`.
- Change size: if you staged changes to more than 400 lines of the program,
  `python3 scripts/check-change-size.py` fails. To see which files count, read
  CONTRIBUTING.md. `python3 scripts/check-change-size.py origin/main` measures a branch the way
  its pull request is measured. For a stacked one, name the branch below it
  instead. Only the owner can let a bigger change through. To do that,
  commit it with `check-change-size` added to `SKIP` (for example
  `SKIP=check-change-size git commit`), then give its pull request the "large
  change" label.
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
- Finished checks: `python3 scripts/report-finished-checks.py` lists each draft
  whose checks all passed. It also lists each pull request that conflicts with
  its base branch. If a check on a pull request did not pass, that pull request
  goes on the list half an hour after the check ended. To run the script, install
  [gh](https://cli.github.com/) and sign in to GitHub. A workflow runs the script
  about every ten minutes. If an LLM agent worked on a listed pull request, the
  workflow writes a comment there. If GitHub does not answer, the script prints a
  message and exits with status 0.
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
  To pick the browser that the tests open, set `SCREEN_CHECK_BROWSER` to
  `chromium`, `firefox`, or `webkit`. Without a setting, the tests open
  `chromium`. The automatic checks run the tests in all three.
  The automatic checks run these tests on every push to the main branch. A pull
  request runs them only when it changes `tools/screen-check` or
  `.github/workflows/screen-check-tests.yml`.
  One of these tests compares the table in the README with the checks in the
  code. That test runs
  without a browser, so the commit hooks run it too.
- A pull request that changes the code that writes layout folders has real
  [JMRI](https://www.jmri.org/) load and save an edited copy of the sample
  layout. See `tools/layout-roundtrip/README.md`, "Check a layout that
  Dispatch-R edited". The workflow is
  `.github/workflows/layout-round-trip.yml`.
- The check scripts' own tests, each on a throwaway repository: every
  `scripts/tests/test-*.sh`, plus `python3 scripts/tests/test-check-private-terms.py`,
  `python3 scripts/tests/test-check-personal-details.py`,
  `python3 scripts/tests/test-check-comment-density.py`
  (needs rustloc), `python3 scripts/tests/test-check-comment-wrap.py`,
  `python3 scripts/tests/test-check-copied-text.py`,
  `python3 scripts/tests/test-check-outside-links.py`,
  `python3 scripts/tests/test-check-roadmap.py`,
  `python3 scripts/tests/test-report-finished-checks.py`,
  `python3 scripts/tests/test-update-names.py`,
  `python3 scripts/tests/test-vale-in-tests.py` (needs Vale),
  `python3 scripts/tests/test-check-commit-wording.py` (needs Vale),
  `python3 scripts/tests/test-check-agent-wording.py` (needs Vale),
  `pre-commit run blank-lines-tests --all-files`,
  `pre-commit run repeated-names-tests --all-files`,
  `pre-commit run changed-assertions-tests --all-files`,
  `python3 scripts/tests/test-check-change-size.py`,
  `python3 tools/layout-roundtrip/tests/test_roundtrip.py`,
  `python3 tools/layout-roundtrip/tests/test_check_edited.py`,
  `pre-commit run ast-grep-tests --all-files`,
  `pre-commit run ast-grep-path-tests --all-files`,
  `python3 scripts/tests/test-review-gate.py`,
  and `python3 scripts/tests/test-review-gate-callers.py`, which fails if any
  known caller of the review gate (`.claude/settings.json`,
  `.pre-commit-config.yaml`, and `scripts/tests/review-gate-callers.txt`) uses
  an option the gate no longer has.
- Editors: `.editorconfig` sets encoding, line ends, and indentation.
- Before a commit: the [pre-commit](https://pre-commit.com) framework runs
  the fast checks on what is staged (`.pre-commit-config.yaml`).
  `pre-commit run --all-files` runs them on everything, and
  `pre-commit install` makes git run them for you, before each commit,
  before each push, on each commit message, and after each commit. Add `-f` to
  replace hooks installed some other way, and run it again when the types of
  hook in `default_install_hook_types` change.
- Review gate, for LLM agents: after you run `pre-commit install`, Claude Code
  cannot commit a change until a reviewer has passed it. The review covers every
  change made since the last commit. The steps of a review are in
  `docs/process/review.md`. The gate also refuses to push a new
  commit until a reviewer has passed it. Commits made by merge, cherry-pick, or
  rebase skip the commit check, so the push check catches them. The commit check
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
- Speed: `cargo bench -p jmri-records --bench mega` fails when a reader
  does much more work than before on a railroad as large as Miniatur Wunderland.
  `cargo bench -p alias-search --bench search` fails when making or searching a
  list of 18,000 entries takes much more work than before.
  `cargo bench -p dispatchrr-inventory --bench item_search` prepares a
  list of 13,000 cars and 5,000 locomotives and then searches it. If either step
  takes much more work than before, the command fails.
  [Gungraun](https://github.com/gungraun/gungraun) counts processor instructions,
  so a slow or busy computer gives the same result. You need
  [Valgrind](https://valgrind.org/), which has no Windows version, and
  `cargo install gungraun-runner --locked --version <the version in Cargo.lock>`. If a
  change is worth the extra work, raise the limit in
  the same change. The limits are in `crates/jmri-records/benches/mega.rs`,
  `crates/alias-search/benches/search.rs`, and
  `crates/dispatchrr-inventory/benches/item_search.rs`.
- `cargo test -p jmri-records --test other_layouts` reads railroads that
  other modelers published. The test for a railroad you have not downloaded is
  shown as ignored. See
  [other-layouts/README.md](../../other-layouts/README.md) for how to download them.
  The nightly run downloads them all, and fails if one is missing.
- On a pull request: `git diff origin/main... > changes.diff` then
  `cargo mutants --in-diff changes.diff` mutates only the changed code.
- Nightly only: `cargo mutants --workspace` (needs
  [cargo-mutants](https://mutants.rs)) changes the code to see whether a test
  fails, [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)'s `cargo llvm-cov --workspace --lcov --output-path lcov.info`
  followed by `cargo crap --workspace --lcov lcov.info --fail-above --threshold 30`
  ([cargo-crap](https://github.com/minikin/cargo-crap)) fails on complicated,
  poorly tested functions, and `cargo deny check advisories` looks for newly
  published security advisories. `sh scripts/save-sample-railroad.sh <JMRI
  folder>`, followed by the tests, shows whether the newest
  [JMRI](https://www.jmri.org/) still saves files that Dispatch-R can read.
  `sh scripts/check-mirror.sh <mirror address>` fails when a commit has been
  on the main branch for more than a day and the project's mirror still does not
  have it.
- Advisory only: if a commit in a pull request has an `Assisted-by:` line, the
  automatic checks also run the [aislop](https://github.com/scanaislop/aislop)
  detector. The detector reads only the files that the pull request changes. The
  job summary lists what the detector finds. The detector never fails a run.
  `.aislop/config.yml` switches off the rules whose reports are false, and gives
  the reasons.
- On a pull request, the automatic checks add a note listing test assertions
  that were changed or removed next to a code change.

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
cargo hack --rust-version check --workspace --all-targets --target x86_64-pc-windows-msvc --locked
cargo hack --rust-version check -p dispatchrr-web -p dispatchrr-equipment -p dispatchrr-inventory --target wasm32-unknown-unknown --locked
```

The last two commands are for the dependencies that are compiled only for
Windows or for the browser. The first two commands skip those dependencies on
[Linux](https://kernel.org/).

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
lowest version of Rust that builds each crate. GitHub runs this script in the job
`rust-version-not-too-high`. To test the script itself, run
`python3 scripts/tests/test-check-rust-versions-needed.py`.

The automatic checks also run some tests on Windows, because Windows reads paths
and links in its own way. To run the same tests on a computer with Windows, turn
on Developer Mode in the Windows settings and run this command in PowerShell or
Git Bash. Without Developer Mode, Windows does not let an ordinary user make the
symbolic links that some tests need. In WSL, the tests run on Linux.

```sh
cargo test --locked --no-fail-fast -p dispatchrr-server-shell -p dispatchrr-server -p dispatchrr-jmri-storage -p jmri-records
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
